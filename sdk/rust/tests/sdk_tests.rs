use kasway_sdk::{
    KaswayClient, KaswayError, compute_webhook_signature, verify_webhook_signature,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn spawn_mock_server(
    status: &'static str,
    content_type: &'static str,
    body: &'static str,
) -> (String, tokio::task::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buf = vec![0u8; 4096];
        let n = socket.read(&mut buf).await.unwrap();
        let req_text = String::from_utf8_lossy(&buf[..n]).to_string();
        let resp = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        socket.write_all(resp.as_bytes()).await.unwrap();
        req_text
    });
    (format!("http://{addr}"), handle)
}

#[tokio::test]
async fn normalizes_url_encodes_path_and_sends_auth_headers() {
    let (base, handle) = spawn_mock_server("200 OK", "application/json", r#"{"ok":true}"#).await;
    let client = KaswayClient::builder()
        .base_url(format!("{base}/api///"))
        .bearer_token("kwt_test")
        .internal_token("internal_secret")
        .build();

    let res = client.public().get_networks_by_network("tn 10/a?b#c").await.unwrap();
    assert_eq!(res["ok"], true);

    let req = handle.await.unwrap();
    assert!(req.starts_with("GET /api/networks/tn%2010%2Fa%3Fb%23c HTTP/1.1"), "{req}");
    let lower = req.to_lowercase();
    assert!(lower.contains("authorization: bearer kwt_test"), "{req}");
    assert!(lower.contains("x-internal-api-token: internal_secret"), "{req}");

    let built = client
        .build_url("stores", Some(&[("page", "2"), ("empty", "")]))
        .unwrap();
    assert_eq!(built.as_str(), format!("{base}/api/stores?page=2"));
}

#[tokio::test]
async fn decodes_json_and_non_json_errors() {
    let (base, _) = spawn_mock_server(
        "422 Unprocessable Entity",
        "application/json",
        r#"{"message":"Invoice expired","code":"invoice_expired"}"#,
    )
    .await;
    let client = KaswayClient::new(format!("{base}/api"));
    let err = client.public().get_networks().await.unwrap_err();
    match err {
        KaswayError::Api { status, message, code, .. } => {
            assert_eq!(status, 422);
            assert_eq!(message, "Invoice expired");
            assert_eq!(code.as_deref(), Some("invoice_expired"));
        }
        other => panic!("unexpected error: {other:?}"),
    }

    let (base2, _) = spawn_mock_server(
        "502 Bad Gateway",
        "text/html",
        "<html>502 Bad Gateway</html>",
    )
    .await;
    let client2 = KaswayClient::new(format!("{base2}/api"));
    let err2 = client2.public().get_networks().await.unwrap_err();
    match err2 {
        KaswayError::Api { status, raw_body, code, .. } => {
            assert_eq!(status, 502);
            assert!(raw_body.contains("502 Bad Gateway"));
            assert!(code.is_none());
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn verifies_webhook_signatures_fail_closed() {
    let secret = "whsec_test_123";
    let ts = "1700000000";
    let body = br#"{"event":"invoice.paid","id":"inv_1"}"#;
    let sig = compute_webhook_signature(secret, ts, body);

    assert!(verify_webhook_signature(secret, ts, body, &sig, Some(300), Some(1700000120)));
    assert!(!verify_webhook_signature(secret, ts, br#"{"event":"invoice.paid","id":"inv_1"} "#, &sig, None, None));
    assert!(!verify_webhook_signature("wrong", ts, body, &sig, None, None));
    assert!(!verify_webhook_signature(secret, ts, body, sig.strip_prefix("sha256=").unwrap(), None, None));
    assert!(!verify_webhook_signature(
        secret,
        ts,
        body,
        &format!("sha256={}", sig[7..].to_uppercase()),
        None,
        None,
    ));
    assert!(!verify_webhook_signature(secret, ts, body, "sha256=deadbeef", None, None));
    assert!(!verify_webhook_signature(
        secret,
        "bad",
        body,
        &compute_webhook_signature(secret, "bad", body),
        Some(300),
        Some(1700000000),
    ));
    assert!(!verify_webhook_signature(secret, ts, body, &sig, Some(300), Some(1700000500)));
}
