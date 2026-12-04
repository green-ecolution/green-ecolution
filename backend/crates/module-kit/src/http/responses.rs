//! The documented responses of the access patterns in [`crate::access::ObjectAccess`].
//!
//! List one set after the success tuple in `#[utoipa::path(responses(...))]`.
//! Entries are applied in order and a later one replaces an earlier one of the
//! same status, so a module's own 409 or 422 goes after the set.

use std::collections::BTreeMap;

use utoipa::{
    IntoResponses, ToSchema,
    openapi::{ContentBuilder, Ref, RefOr, Response, ResponseBuilder},
};

use crate::http::error::ErrorBody;

const INVALID_QUERY: &str = "Invalid query parameter or `X-Organization-Scope` header (code `request.validation_failed`, or `organization_scope.invalid`)";
const INVALID_SCOPE: &str = "Malformed `X-Organization-Scope` header (code `organization_scope.invalid`) or malformed path parameter (code `request.malformed_path_parameter`)";
const INVALID_SCOPE_OR_BODY: &str = "Malformed `X-Organization-Scope` header (code `organization_scope.invalid`), malformed path parameter (code `request.malformed_path_parameter`) or request body with invalid syntax (code `request.malformed_body`)";
const UNAUTHORIZED: &str = "Unauthorized";
const GUARD: &str = "The module is released in no organization the caller reaches (code `module.disabled`), or the scope is outside the caller's organizations (code `organization_scope.invalid`)";
const INVALID_INPUT: &str = "Invalid input (code `request.validation_failed`), malformed `X-Organization-Scope` header (code `organization_scope.invalid`), or malformed path parameter (code `request.malformed_path_parameter`)";
const MALFORMED_BODY: &str = "Request body of the wrong shape (code `request.malformed_body`)";
const NOT_FOUND: &str = "Not found, or not visible to the caller";
const CREATE_UNPROCESSABLE: &str = "Request body of the wrong shape (code `request.malformed_body`), or no organization to create in (code `organization.missing`)";
const INTERNAL: &str = "Internal server error";

fn error(description: &str) -> RefOr<Response> {
    ResponseBuilder::new()
        .description(description)
        .content(
            "application/json",
            ContentBuilder::new()
                .schema(Some(Ref::from_schema_name(ErrorBody::name())))
                .build(),
        )
        .build()
        .into()
}

fn set(entries: &[(&str, &str)]) -> BTreeMap<String, RefOr<Response>> {
    entries
        .iter()
        .map(|(status, description)| ((*status).to_string(), error(description)))
        .collect()
}

pub struct ListResponses;

impl IntoResponses for ListResponses {
    fn responses() -> BTreeMap<String, RefOr<Response>> {
        set(&[
            ("400", INVALID_QUERY),
            ("401", UNAUTHORIZED),
            ("403", GUARD),
            ("500", INTERNAL),
        ])
    }
}

pub struct ReadResponses;

impl IntoResponses for ReadResponses {
    fn responses() -> BTreeMap<String, RefOr<Response>> {
        set(&[
            ("400", INVALID_SCOPE),
            ("401", UNAUTHORIZED),
            ("403", GUARD),
            (
                "404",
                "Not found, not visible to the caller, or the module is off in its organization",
            ),
            ("500", INTERNAL),
        ])
    }
}

pub struct CreateResponses;

impl IntoResponses for CreateResponses {
    fn responses() -> BTreeMap<String, RefOr<Response>> {
        set(&[
            ("400", INVALID_INPUT),
            ("401", UNAUTHORIZED),
            (
                "403",
                "Missing the create right, scope outside the caller's organizations (code `organization_scope.invalid`), or the module is off in the organization (code `module.disabled`)",
            ),
            ("422", CREATE_UNPROCESSABLE),
            ("500", INTERNAL),
        ])
    }
}

pub struct UpdateResponses;

impl IntoResponses for UpdateResponses {
    fn responses() -> BTreeMap<String, RefOr<Response>> {
        set(&[
            ("400", INVALID_INPUT),
            ("401", UNAUTHORIZED),
            (
                "403",
                "Missing the update right, scope outside the caller's organizations (code `organization_scope.invalid`), or the module is off in the organization (code `module.disabled`)",
            ),
            ("404", NOT_FOUND),
            ("422", MALFORMED_BODY),
            ("500", INTERNAL),
        ])
    }
}

pub struct DeleteResponses;

impl IntoResponses for DeleteResponses {
    fn responses() -> BTreeMap<String, RefOr<Response>> {
        set(&[
            ("400", INVALID_SCOPE),
            ("401", UNAUTHORIZED),
            (
                "403",
                "Missing the delete right, scope outside the caller's organizations (code `organization_scope.invalid`), or the module is off in the organization (code `module.disabled`)",
            ),
            ("404", NOT_FOUND),
            ("500", INTERNAL),
        ])
    }
}

pub struct TransferResponses;

impl IntoResponses for TransferResponses {
    fn responses() -> BTreeMap<String, RefOr<Response>> {
        set(&[
            ("400", INVALID_SCOPE_OR_BODY),
            ("401", UNAUTHORIZED),
            (
                "403",
                "Missing the update right in the source or the target organization, scope outside the caller's organizations (code `organization_scope.invalid`), or the module is off there (code `module.disabled`)",
            ),
            ("404", "Object or organization not found"),
            ("422", MALFORMED_BODY),
            ("500", INTERNAL),
        ])
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;
    use utoipa_axum::{router::OpenApiRouter, routes};

    use super::UpdateResponses;

    #[utoipa::path(put, path = "/things/{id}",
        params(("id" = uuid::Uuid, Path)),
        responses(
            (status = 200, description = "updated"),
            UpdateResponses,
            (status = 409, description = "own"),
            (status = 422, description = "own 422"),
        )
    )]
    async fn update_thing() {}

    #[utoipa::path(put, path = "/others/{id}",
        params(("id" = uuid::Uuid, Path)),
        responses(
            (status = 200, description = "updated"),
            (status = 422, description = "early 422"),
            UpdateResponses,
        )
    )]
    async fn update_other() {}

    fn responses_of(path: &str) -> serde_json::Map<String, Value> {
        let spec = OpenApiRouter::<()>::new()
            .routes(routes!(update_thing))
            .routes(routes!(update_other))
            .into_openapi();
        let spec = serde_json::to_value(spec).unwrap();
        spec["paths"][path]["put"]["responses"]
            .as_object()
            .unwrap()
            .clone()
    }

    #[test]
    fn a_later_tuple_replaces_the_sets_status() {
        let responses = responses_of("/things/{id}");

        let statuses: Vec<&str> = responses.keys().map(String::as_str).collect();
        assert_eq!(
            statuses,
            ["200", "400", "401", "403", "404", "409", "422", "500"]
        );
        assert_eq!(responses["409"]["description"], "own");
        assert_eq!(responses["422"]["description"], "own 422");
        assert_eq!(
            responses["403"]["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/ErrorBody"
        );
    }

    #[test]
    fn every_set_documents_the_scope_header() {
        use utoipa::IntoResponses;

        use super::{
            CreateResponses, DeleteResponses, ListResponses, ReadResponses, TransferResponses,
        };

        for responses in [
            ListResponses::responses(),
            ReadResponses::responses(),
            CreateResponses::responses(),
            UpdateResponses::responses(),
            DeleteResponses::responses(),
            TransferResponses::responses(),
        ] {
            assert!(responses.contains_key("400"));
        }
        let read = serde_json::to_value(ReadResponses::responses()).unwrap();
        assert!(
            read["400"]["description"]
                .as_str()
                .unwrap()
                .contains("organization_scope.invalid")
        );
    }

    #[test]
    fn the_set_replaces_an_earlier_tuple() {
        let responses = responses_of("/others/{id}");

        assert_eq!(
            responses["422"]["description"],
            "Request body of the wrong shape (code `request.malformed_body`)"
        );
    }
}
