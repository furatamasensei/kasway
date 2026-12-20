use laravel::http::{Response, header};
use laravel::prelude::*;
use laravel::view::Html;

const OPENAPI_SPEC: &str = include_str!("../../../resources/openapi.json");
const SCALAR_HTML: &str = r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Kasway API Reference</title>
  </head>
  <body>
    <script id="api-reference" data-url="/api/openapi.json"></script>
    <script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference"></script>
  </body>
</html>
"#;

pub async fn spec() -> Response {
    (
        [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
        OPENAPI_SPEC,
    )
        .into_response()
}

pub async fn show() -> Html {
    Html::raw(SCALAR_HTML)
}
