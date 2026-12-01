#![cfg(feature = "realtime")]
mod common;
use a13n::{RealtimeEvent, models::RealtimeSessionTicket};
use bytes::Bytes;
use common::{Reply, sample, server};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio_tungstenite::{
    accept_hdr_async,
    tungstenite::{
        Message,
        handshake::server::{Request, Response},
    },
};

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
        ws.send(Message::Text(
            r#"{"type":"approval_required","call_id":"call","name":"review","arguments":"{}"}"#
                .into(),
        ))
        .await
        .unwrap();
        ws.send(Message::Text(
            r#"{"type":"ending","reason":"duration_limit"}"#.into(),
        ))
        .await
        .unwrap();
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
    let mut ticket = sample("RealtimeSessionTicket");
    ticket["ticket"] = json!("fixture-ticket");
    ticket["run_id"] = json!("rt_run");
    ticket["subprotocol"] = json!("a13n.realtime.v1");
    ticket["websocket_path"] = json!("/api/v1/workspaces/w/realtime");
    let ticket: RealtimeSessionTicket = serde_json::from_value(ticket).unwrap();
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
    assert!(
        matches!(socket.next().await.unwrap(), Some(RealtimeEvent::ApprovalRequired { call_id, name, arguments }) if call_id == "call" && name == "review" && arguments == "{}")
    );
    assert!(
        matches!(socket.next().await.unwrap(), Some(RealtimeEvent::Ending { reason }) if reason == "duration_limit")
    );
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
