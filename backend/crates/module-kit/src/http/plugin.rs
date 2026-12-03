use std::sync::Arc;

use axum::{
    extract::{FromRef, FromRequestParts},
    http::{header, request::Parts},
};

use domain::plugin::Plugin;

use crate::{
    error::{AuthError, Feature, ServiceError},
    ports::PluginKeyVerifier,
};

/// Authenticated plugin behind an API key. Separate from `AuthUserExtractor`
/// because a plugin is not a person and carries no Keycloak identity.
pub struct PluginPrincipal(pub Plugin);

/// What [`PluginPrincipal`] needs from a router's state, so any state that
/// can hand one out may authenticate plugins.
#[derive(Clone)]
pub struct PluginAuthenticator(pub Arc<dyn PluginKeyVerifier>);

impl PluginAuthenticator {
    pub fn enabled(&self) -> bool {
        self.0.enabled()
    }
}

/// A module crate cannot implement `FromRef<Arc<ItsState>>` for this type
/// (orphan rule), so any `Arc` state that exposes an authenticator via
/// `AsRef` gets it here.
impl<T: AsRef<PluginAuthenticator>> FromRef<Arc<T>> for PluginAuthenticator {
    fn from_ref(state: &Arc<T>) -> Self {
        AsRef::<PluginAuthenticator>::as_ref(&**state).clone()
    }
}

impl<S: Send + Sync> FromRequestParts<S> for PluginPrincipal
where
    PluginAuthenticator: FromRef<S>,
{
    type Rejection = ServiceError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let auth = PluginAuthenticator::from_ref(state);
        if !auth.enabled() {
            return Err(ServiceError::FeatureDisabled {
                feature: Feature::Plugins,
            });
        }

        let raw = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .ok_or(AuthError::MissingToken)?;

        Ok(Self(auth.0.authenticate(raw).await?))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::{Router, body::Body, http::Request, response::IntoResponse, routing::get};
    use tower::ServiceExt;

    use super::{PluginAuthenticator, PluginPrincipal};
    use crate::{
        error::{Feature, ServiceError},
        fakes::FakePluginKeys,
    };

    struct State {
        plugin_auth: PluginAuthenticator,
    }

    impl AsRef<PluginAuthenticator> for State {
        fn as_ref(&self) -> &PluginAuthenticator {
            &self.plugin_auth
        }
    }

    async fn code_of(
        response: axum::response::Response,
    ) -> (axum::http::StatusCode, Option<String>) {
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        (status, body["code"].as_str().map(str::to_owned))
    }

    #[tokio::test]
    async fn plugin_routes_answer_feature_disabled_when_plugins_are_off() {
        let state = Arc::new(State {
            plugin_auth: PluginAuthenticator(Arc::new(FakePluginKeys::disabled())),
        });
        let app = Router::new()
            .route("/ingest", get(|_: PluginPrincipal| async { "ok" }))
            .with_state(state);

        let response = app
            .oneshot(
                Request::get("/ingest")
                    .header(
                        "authorization",
                        "Bearer gep_00000000-0000-0000-0000-000000000000.secret",
                    )
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        let expected = ServiceError::FeatureDisabled {
            feature: Feature::Plugins,
        }
        .into_response();
        assert_eq!(code_of(response).await, code_of(expected).await);
    }
}
