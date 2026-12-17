use crate::common::{Reply, sample, server};
use a13n::{RealtimeEvent, models::RealtimeSessionTicket};
use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio_tungstenite::{
    accept_hdr_async,
    tungstenite::{
        Message,
        handshake::server::{Request, Response},
    },
};

fn desktop_overlay() -> Value {
    json!({"type":"desktop_overlay","snapshot":{
        "revision":3,
        "target":{"mount":"workspace","target_id":null,"share_epoch":4},
        "virtual_cursor":{"x":1000,"y":0,"action":"move"},"ttl_ms":0,
        "items":[
            {"kind":"point","id":"p","label":null,"tone":"accent","x":1,"y":2},
            {"kind":"label","id":"l","label":null,"tone":"info","x":1,"y":2,"text":"note"},
            {"kind":"box","id":"b","label":"box","tone":"warning","x":1,"y":2,"width":3,"height":4},
            {"kind":"ellipse","id":"e","label":null,"tone":"success","x":2,"y":1,"width":4,"height":3},
            {"kind":"arrow","id":"a","label":null,"tone":"info","x1":1,"y1":2,"x2":3,"y2":4}
        ]
    }})
}

fn ticket(path: &str) -> RealtimeSessionTicket {
    let mut ticket = sample("RealtimeSessionTicket");
    ticket["ticket"] = json!("fixture-ticket");
    ticket["run_id"] = json!("rt_run");
    ticket["subprotocol"] = json!("a13n.realtime.v1");
    ticket["websocket_path"] = json!(path);
    serde_json::from_value(ticket).unwrap()
}

#[tokio::test]
// Tungstenite fixes the handshake callback's error type to an HTTP response.
#[allow(clippy::result_large_err)]
async fn realtime_tls_handshake_keeps_the_service_base_path() {
    use rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
    use std::sync::Arc;
    use tokio_rustls::TlsAcceptor;

    // Self-signed loopback material for this fixture only; the client validates TLS.
    let cert = include_bytes!("../fixtures/realtime-loopback-cert.pem");
    let key = include_bytes!("../fixtures/realtime-loopback-key.pem");
    let config = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from_pem_slice(cert).unwrap()],
            PrivateKeyDer::from_pem_slice(key).unwrap(),
        )
        .unwrap();
    let acceptor = TlsAcceptor::from(Arc::new(config));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("https://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        for prefix in ["/a13n", "/a13n", ""] {
            let (socket, _) = listener.accept().await.unwrap();
            let socket = acceptor.accept(socket).await.unwrap();
            accept_hdr_async(socket, |request: &Request, mut reply: Response| {
                assert_eq!(
                    request.uri().to_string(),
                    format!("{prefix}/api/v1/workspaces/w/realtime")
                );
                reply.headers_mut().insert(
                    "sec-websocket-protocol",
                    "a13n.realtime.v1".parse().unwrap(),
                );
                Ok(reply)
            })
            .await
            .unwrap();
        }
    });
    for prefix in ["/a13n", "/a13n/", "/"] {
        let sdk = a13n::Client::builder(format!("{base}{prefix}"))
            .ca_bundle(cert)
            .unwrap()
            .build()
            .unwrap();
        sdk.realtime()
            .connect(ticket("/api/v1/workspaces/w/realtime"))
            .await
            .unwrap();
    }
    server.await.unwrap();
}

#[tokio::test]
async fn realtime_rejects_invalid_ticket_path_before_the_handshake() {
    let sdk = a13n::Client::public("https://127.0.0.1:1/a13n").unwrap();
    for path in [
        "//another.example/api/v1/realtime",
        "/api//realtime",
        "/api\\realtime",
        "/api/realtime?redirect=other",
        "/api/realtime#fragment",
        "/../api/v1/realtime",
        "/%2E%2e/api/v1/realtime",
        "/api/.%2E/../realtime",
    ] {
        assert!(
            matches!(
                sdk.realtime().connect(ticket(path)).await,
                Err(a13n::Error::InvalidInput)
            ),
            "accepted {path}"
        );
    }
}

#[tokio::test]
// Tungstenite fixes the handshake callback's error type to an HTTP response.
#[allow(clippy::result_large_err)]
async fn realtime_pcm_and_stop_use_the_ticket_and_fall_back_to_the_http_run() {
    let mut http = server(|_| {
        let mut run = sample("RunView");
        run["id"] = json!("rt_run");
        run["status"] = json!("completed");
        run["output"] = json!("spoken result");
        Reply::json(200, run)
    })
    .await;
    // The relative WebSocket path shares the origin used for authoritative readback.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let http_origin = http.url.clone();
    let raw: Value =
        serde_json::from_str(include_str!("../../contract/realtime-stream.schema.json")).unwrap();
    let definitions = &raw["$defs"];
    let limit_arms = definitions["LimitReason"]["anyOf"].as_array().unwrap();
    let mut reasons = definitions["RealtimeCompletionReason"]["enum"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(limit_arms[0]["$ref"], "#/$defs/RealtimeCompletionReason");
    reasons.push(limit_arms[1]["const"].clone());
    let received_reasons = reasons.clone();
    let input_arms = definitions["MessageInput"]["anyOf"].as_array().unwrap();
    assert_eq!(input_arms[0]["required"], json!(["text"]));
    assert_eq!(input_arms[1]["required"], json!(["asset_ids"]));
    let socket_task = tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        let mut ws = accept_hdr_async(socket, |request: &Request, mut reply: Response| {
            assert_eq!(request.uri().path(), "/api/v1/workspaces/w/realtime");
            assert_eq!(
                request.headers()["sec-websocket-protocol"],
                "a13n.realtime.v1, fixture-ticket"
            );
            assert!(request.headers().get("authorization").is_none());
            reply.headers_mut().insert(
                "sec-websocket-protocol",
                "a13n.realtime.v1".parse().unwrap(),
            );
            Ok(reply)
        })
        .await
        .unwrap();
        ws.send(Message::Text(r#"{"type":"ready","accepts_text":true,"supports_interruption":true,"audio_input_hz":16000,"audio_output_hz":24000,"audio_hz":16000}"#.into()))
            .await
            .unwrap();
        assert_eq!(
            ws.next().await.unwrap().unwrap(),
            Message::Binary(Bytes::from_static(&[0, 0, 1, 0]))
        );
        assert_eq!(
            ws.next().await.unwrap().unwrap(),
            Message::Binary(Bytes::from(vec![0; 16_384]))
        );
        for input in [
            json!({"type":"input","text":"hello","asset_ids":[]}),
            json!({"type":"input","text":"","asset_ids":["ast_00000000000000000000"]}),
        ] {
            let message = ws.next().await.unwrap().unwrap().into_text().unwrap();
            assert_eq!(serde_json::from_str::<Value>(&message).unwrap(), input);
        }
        ws.send(Message::Text(
            r#"{"type":"approval_required","call_id":"call","name":"review","arguments":"{}"}"#
                .into(),
        ))
        .await
        .unwrap();
        let tagged = desktop_overlay();
        for frame in [
            tagged.clone(),
            json!({"snapshot": tagged["snapshot"]}),
            json!({"type":"future", "snapshot": tagged["snapshot"]}),
            json!({"type":null, "snapshot": tagged["snapshot"]}),
            json!({"snapshot": {}}),
        ] {
            ws.send(Message::Text(frame.to_string().into()))
                .await
                .unwrap();
        }
        for reason in received_reasons {
            ws.send(Message::Text(
                json!({"type":"ending","reason":reason}).to_string().into(),
            ))
            .await
            .unwrap();
        }
        ws.send(Message::Text(
            r#"{"type":"playback_position","offset":24}"#.into(),
        ))
        .await
        .unwrap();
        ws.send(Message::Binary(Bytes::from_static(&[2, 0])))
            .await
            .unwrap();
        assert_eq!(
            ws.next()
                .await
                .unwrap()
                .unwrap()
                .into_text()
                .unwrap()
                .as_str(),
            r#"{"type":"stop"}"#
        );
        ws.close(None).await.unwrap();

        // Forward one HTTP read to the ordinary test fixture and preserve the origin.
        let (mut incoming, _) = listener.accept().await.unwrap();
        let mut upstream = tokio::net::TcpStream::connect(
            http_origin
                .trim_start_matches("http://")
                .trim_end_matches("/prefix"),
        )
        .await
        .unwrap();
        tokio::io::copy_bidirectional(&mut incoming, &mut upstream)
            .await
            .unwrap();
    });
    let ticket = ticket("/api/v1/workspaces/w/realtime");
    assert!(!format!("{ticket:?}").contains("fixture-ticket"));
    let sdk = a13n::Client::new(base, "http-only-key").unwrap();
    let mut socket = sdk.realtime().connect(ticket).await.unwrap();
    assert!(matches!(
        socket.next().await.unwrap(),
        Some(RealtimeEvent::Ready {
            supports_interruption: true,
            audio_input_hz: 16_000,
            audio_output_hz: 24_000,
            audio_hz: Some(16_000)
        })
    ));
    for size in [0, 1, 3, 16_385, 16_386] {
        assert!(matches!(
            socket.pcm(Bytes::from(vec![0; size])).await,
            Err(a13n::Error::InvalidInput)
        ));
    }
    socket.pcm(Bytes::from_static(&[0, 0, 1, 0])).await.unwrap();
    socket.pcm(Bytes::from(vec![0; 16_384])).await.unwrap();
    assert!(matches!(
        socket.input(" ", &[]).await,
        Err(a13n::Error::InvalidInput)
    ));
    socket.input("hello", &[]).await.unwrap();
    socket
        .input("", &["ast_00000000000000000000".into()])
        .await
        .unwrap();
    assert!(
        matches!(socket.next().await.unwrap(), Some(RealtimeEvent::ApprovalRequired { call_id, name, arguments }) if call_id == "call" && name == "review" && arguments == "{}")
    );
    let Some(RealtimeEvent::DesktopOverlay(overlay)) = socket.next().await.unwrap() else {
        panic!("expected typed desktop_overlay frame");
    };
    use a13n::{OverlayItem, OverlayShape, OverlayShapeKind};
    assert!(matches!(
        overlay.snapshot.items.as_slice(),
        [
            OverlayItem::Point(_),
            OverlayItem::Label(_),
            OverlayItem::Shape(OverlayShape {
                kind: OverlayShapeKind::Box,
                ..
            }),
            OverlayItem::Shape(OverlayShape {
                kind: OverlayShapeKind::Ellipse,
                ..
            }),
            OverlayItem::Arrow(_)
        ]
    ));
    assert_eq!(serde_json::to_value(&overlay).unwrap(), desktop_overlay());
    let Some(RealtimeEvent::DesktopOverlay(snapshot_only)) = socket.next().await.unwrap() else {
        panic!("expected typed desktop_overlay frame with omitted type");
    };
    assert_eq!(snapshot_only, overlay);
    for _ in 0..3 {
        assert!(matches!(
            socket.next().await,
            Err(a13n::Error::RealtimeConnection)
        ));
    }
    for expected in reasons {
        assert!(
            matches!(socket.next().await.unwrap(), Some(RealtimeEvent::Ending { reason }) if expected == reason)
        );
    }
    assert!(matches!(
        socket.next().await.unwrap(),
        Some(RealtimeEvent::PlaybackPosition { offset: 24 })
    ));
    assert!(
        matches!(socket.next().await.unwrap(), Some(RealtimeEvent::Pcm(data)) if data == Bytes::from_static(&[2, 0]))
    );
    socket.stop().await.unwrap();
    assert!(socket.next().await.unwrap().is_none());
    assert_eq!(socket.result().await.unwrap().text(), Some("spoken result"));
    assert_eq!(
        http.requests.recv().await.unwrap().target,
        "/api/v1/runs/rt_run?view=detailed"
    );
    tokio::time::timeout(std::time::Duration::from_secs(2), socket_task)
        .await
        .unwrap()
        .unwrap();
}
