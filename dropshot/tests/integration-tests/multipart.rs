// Copyright 2023 Oxide Computer Company

//! Test cases for multipart form-data.

use dropshot::test_util::read_string;
use dropshot::{
    ApiDescription, Body, HttpError, MultipartBody, RequestContext, endpoint,
};
use http::{Method, Response, StatusCode};

use crate::common;

extern crate slog;

fn api() -> ApiDescription<usize> {
    let mut api = ApiDescription::new();
    api.register(api_multipart).unwrap();
    api.register(api_multipart_limited).unwrap();
    api
}

#[endpoint {
    method = POST,
    path = "/upload",
}]
async fn api_multipart(
    _rqctx: RequestContext<usize>,
    mut body: MultipartBody,
) -> Result<Response<Body>, HttpError> {
    // Iterate over the fields, use `next_field()` to get the next field.
    let mut contents = Vec::new();
    while let Some(field) = body.content.next_field().await.unwrap() {
        // Process the field data chunks e.g. store them in a file.
        if let Ok(bytes) = field.bytes().await {
            contents.extend(bytes)
        }
    }

    Ok(Response::builder().status(StatusCode::OK).body(contents.into())?)
}

fn multipart_error(e: multer::Error) -> HttpError {
    if let multer::Error::StreamReadFailed(inner) = &e {
        if let Some(http_err) = inner.downcast_ref::<HttpError>() {
            return HttpError::for_bad_request(
                None,
                http_err.external_message.clone(),
            );
        }
    }

    HttpError::for_bad_request(None, format!("multipart error: {}", e))
}

#[endpoint {
    method = POST,
    path = "/upload_limited",
    request_body_max_bytes = 1024,
}]
async fn api_multipart_limited(
    _rqctx: RequestContext<usize>,
    mut body: MultipartBody,
) -> Result<Response<Body>, HttpError> {
    let mut total = 0usize;
    while let Some(field) =
        body.content.next_field().await.map_err(multipart_error)?
    {
        total += field.bytes().await.map_err(multipart_error)?.len();
    }

    Ok(Response::builder()
        .status(StatusCode::OK)
        .body(total.to_string().into())?)
}

#[tokio::test]
async fn test_multipart_client() {
    let api = api();
    let testctx = common::test_setup("multipart_client", api);

    let test_string = "abcd";
    let uri = testctx.client_testctx.url("/upload");
    let request = hyper::Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("Content-Type", "multipart/form-data; boundary=Y-BOUNDARY")
        .body(
            format!(
                "--Y-BOUNDARY\r\n\
                Content-Disposition: form-data; name=\"my_text_field\"\r\n\
                \r\n\
                {}\r\n\
                --Y-BOUNDARY\r\n\
                Content-Disposition: form-data; name=\"my_text_field\"\r\n\
                \r\n\
                {}\r\n\
                --Y-BOUNDARY--\r\n\
                ",
                test_string, test_string,
            )
            .into(),
        )
        .expect("attempted to construct invalid request");
    let mut response = testctx
        .client_testctx
        .make_request_with_request(request, http::StatusCode::OK)
        .await
        .expect("expected success");
    let body = read_string(&mut response).await;
    assert_eq!(body, format!("{}{}", test_string, test_string));

    testctx.teardown().await;
}

#[tokio::test]
async fn multipart_under_limit_accepted() {
    let api = api();
    let testctx = common::test_setup("multipart_under_limit", api);

    let uri = testctx.client_testctx.url("/upload_limited");
    let request = hyper::Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("Content-Type", "multipart/form-data; boundary=Y-BOUNDARY")
        .body(
            "--Y-BOUNDARY\r\n\
            Content-Disposition: form-data; name=\"small\"\r\n\
            \r\n\
            hello\r\n\
            --Y-BOUNDARY--\r\n"
                .to_owned()
                .into(),
        )
        .expect("attempted to construct invalid request");
    let mut response = testctx
        .client_testctx
        .make_request_with_request(request, http::StatusCode::OK)
        .await
        .expect("expected success");
    let body = read_string(&mut response).await;
    assert_eq!(body, "5");

    testctx.teardown().await;
}

#[tokio::test]
async fn oversized_multipart_body_rejected() {
    let api = api();
    let testctx = common::test_setup("multipart_limit", api);

    let uri = testctx.client_testctx.url("/upload_limited");
    let big_field = "a".repeat(8 * 1024 * 1024);
    let request = hyper::Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("Content-Type", "multipart/form-data; boundary=Y-BOUNDARY")
        .body(
            format!(
                "--Y-BOUNDARY\r\n\
                Content-Disposition: form-data; name=\"big\"\r\n\
                \r\n\
                {}\r\n\
                --Y-BOUNDARY--\r\n",
                big_field
            )
            .into(),
        )
        .expect("attempted to construct invalid request");
    let err = testctx
        .client_testctx
        .make_request_with_request(request, http::StatusCode::BAD_REQUEST)
        .await
        .unwrap_err();
    assert!(
        err.message
            .contains("request body exceeded maximum size of 1024 bytes"),
        "unexpected error message: {}",
        err.message
    );

    testctx.teardown().await;
}

#[tokio::test]
async fn missing_boundary() {
    let api = api();
    let testctx = common::test_setup("multipart_client", api);

    let uri = testctx.client_testctx.url("/upload");
    let request = hyper::Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("Content-Type", "multipart/form-data")
        .body(
            "--Y-BOUNDARY\r\n\
                Content-Disposition: form-data; name=\"my_text_field\"\r\n\
                \r\n\
                hello\r\n"
                .to_owned()
                .into(),
        )
        .expect("attempted to construct invalid request");
    let response = testctx
        .client_testctx
        .make_request_with_request(request, http::StatusCode::BAD_REQUEST)
        .await;
    let err = response.unwrap_err();
    assert_eq!(err.message, "missing boundary in content-type header");

    testctx.teardown().await;
}

#[tokio::test]
async fn no_content_type() {
    let api = api();
    let testctx = common::test_setup("multipart_client", api);

    let uri = testctx.client_testctx.url("/upload");
    let request = hyper::Request::builder()
        .method(Method::POST)
        .uri(uri)
        .body(
            "--Y-BOUNDARY\r\n\
                Content-Disposition: form-data; name=\"my_text_field\"\r\n\
                \r\n\
                hello\r\n"
                .to_owned()
                .into(),
        )
        .expect("attempted to construct invalid request");
    let response = testctx
        .client_testctx
        .make_request_with_request(request, http::StatusCode::BAD_REQUEST)
        .await;
    let err = response.unwrap_err();
    assert_eq!(err.message, "missing content-type header");

    testctx.teardown().await;
}

#[tokio::test]
async fn weird_content_type() {
    let api = api();
    let testctx = common::test_setup("multipart_client", api);

    let uri = testctx.client_testctx.url("/upload");
    let request = hyper::Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("Content-Type", vec![0xf0, 0x28, 0x8c, 0xbc])
        .body(
            "--Y-BOUNDARY\r\n\
                Content-Disposition: form-data; name=\"my_text_field\"\r\n\
                \r\n\
                hello\r\n"
                .to_owned()
                .into(),
        )
        .expect("attempted to construct invalid request");
    let response = testctx
        .client_testctx
        .make_request_with_request(request, http::StatusCode::BAD_REQUEST)
        .await;
    let err = response.unwrap_err();
    assert_eq!(
        err.message,
        "invalid content type: failed to convert header to a str"
    );

    testctx.teardown().await;
}
