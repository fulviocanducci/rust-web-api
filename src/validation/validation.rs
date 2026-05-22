use axum::{
    Json,
    http::StatusCode,
};

use serde::Serialize;

use std::collections::HashMap;

use validator::ValidationErrors;

#[derive(Serialize)]
pub struct ValidationErrorResponse {
    pub errors:
        HashMap<String, Vec<String>>,
}

pub fn validation_error_response(
    errors: ValidationErrors
)
-> (
    StatusCode,
    Json<ValidationErrorResponse>
) {

    let mut map = HashMap::new();

    for (field, field_errors)
        in errors.field_errors()
    {

        let messages = field_errors
            .iter()
            .map(|e| {

                e.message
                    .clone()
                    .unwrap_or_default()
                    .to_string()

            })
            .collect();

        map.insert(
            field.to_string(),
            messages
        );

    }

    (
        StatusCode::BAD_REQUEST,
        Json(
            ValidationErrorResponse {
                errors: map,
            }
        ),
    )

}