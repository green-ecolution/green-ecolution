use irrigation_domain::cluster::ClusterError;

use module_kit::error::{ErrorClass, ModuleError, ModuleErrorKind, ServiceError};

#[derive(Debug, thiserror::Error)]
pub enum IrrigationError {
    #[error(transparent)]
    Core(#[from] ServiceError),
    #[error("tree is part of a cluster")]
    TreeInCluster,
    #[error("the selected trees belong to a different organization than the cluster")]
    TreesVsCluster,
}

pub const TREE_IN_CLUSTER: &str = "irrigation.tree.in_cluster";

impl ModuleError for IrrigationError {
    fn core(err: ServiceError) -> Self {
        Self::Core(err)
    }

    fn classify(self) -> ErrorClass {
        use ModuleErrorKind::{Conflict, Unprocessable};
        let (kind, code) = match self {
            Self::Core(inner) => return ErrorClass::Core(inner),
            Self::TreeInCluster => (Conflict, TREE_IN_CLUSTER),
            // Not a conflict with stored state: the request links two
            // entities that may not be linked, which is an input problem.
            Self::TreesVsCluster => (
                Unprocessable,
                "irrigation.cluster.trees_in_other_organization",
            ),
        };
        ErrorClass::Own { kind, code }
    }
}

module_kit::core_error_conversions!(IrrigationError);

impl From<ClusterError> for IrrigationError {
    fn from(e: ClusterError) -> Self {
        match e {
            ClusterError::Validation(v) => Self::Core(ServiceError::Validation(v)),
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::{http::StatusCode, response::IntoResponse};
    use domain::{RepositoryError, shared::error::ValidationError};

    use super::*;

    async fn body_of(response: axum::response::Response) -> serde_json::Value {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[test]
    fn irrigation_errors_carry_their_namespaced_codes() {
        let cases = [
            (IrrigationError::TreeInCluster, "irrigation.tree.in_cluster"),
            (
                IrrigationError::TreesVsCluster,
                "irrigation.cluster.trees_in_other_organization",
            ),
        ];
        for (err, code) in cases {
            assert_eq!(ServiceError::from(err).code(), code);
        }
    }

    #[test]
    fn a_core_error_passes_through_unchanged() {
        let err = ServiceError::from(IrrigationError::from(RepositoryError::NotFound));
        assert!(matches!(
            err,
            ServiceError::Repository(RepositoryError::NotFound)
        ));
    }

    #[test]
    fn a_cluster_error_reaches_the_core_validation_code() {
        let err = ServiceError::from(IrrigationError::from(ClusterError::Validation(
            ValidationError::TooLong {
                field: "irrigation.cluster.name",
                max: 255,
                got: 300,
            },
        )));
        assert!(matches!(err, ServiceError::Validation(_)));
        assert_eq!(err.code(), "request.validation_failed");
    }

    #[tokio::test]
    async fn a_conflict_names_its_cause_so_the_client_can_word_it() {
        let response = ServiceError::from(IrrigationError::TreeInCluster).into_response();
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = body_of(response).await;
        assert_eq!(
            body["code"], "irrigation.tree.in_cluster",
            "a bare 409 cannot tell twelve causes apart"
        );
        assert!(body.get("validation").is_none());
    }

    #[tokio::test]
    async fn a_mismatch_is_unprocessable_and_names_the_relation() {
        let response = ServiceError::from(IrrigationError::TreesVsCluster).into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let body = body_of(response).await;
        assert_eq!(
            body["code"],
            "irrigation.cluster.trees_in_other_organization"
        );
        assert!(
            body["error"].as_str().unwrap().contains("cluster"),
            "message must name the violated relation, got: {body}"
        );
    }
}
