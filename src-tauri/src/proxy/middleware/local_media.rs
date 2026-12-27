// 限制誰可以用本機檔案路徑當圖片、音訊或影片來源。
//
// 請求內容可以寫 `file:///C:/...` 或普通路徑，由代理讀檔後送往上游。區網或通道另一端的
// 用戶端若能這樣做，就等於能讀取這台電腦上的檔案，所以只有直接來自本機的請求才放行。

use std::future::Future;
use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, Request},
    middleware::Next,
    response::Response,
};

use super::internal::is_loopback_peer;

tokio::task_local! {
    static LOCAL_FILES_ALLOWED: bool;
}

/// Headers a reverse proxy or tunnel on this host adds; their presence means the real
/// client is somewhere else even though the TCP peer is loopback.
const FORWARDING_HEADERS: [&str; 4] = [
    "x-forwarded-for",
    "x-real-ip",
    "forwarded",
    "cf-connecting-ip",
];

fn is_unproxied_loopback(request: &Request) -> bool {
    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .is_some_and(|ConnectInfo(peer)| is_loopback_peer(*peer))
        && !FORWARDING_HEADERS
            .iter()
            .any(|name| request.headers().contains_key(*name))
}

/// Whether the current request may name a local file as a media source.
/// Outside a request scope (including tasks spawned from one) the answer is no.
pub fn local_files_allowed() -> bool {
    LOCAL_FILES_ALLOWED
        .try_with(|allowed| *allowed)
        .unwrap_or(false)
}

/// Run `future` with an explicit decision, for work that outlives the request task.
pub async fn with_local_files<F: Future>(allowed: bool, future: F) -> F::Output {
    LOCAL_FILES_ALLOWED.scope(allowed, future).await
}

pub async fn local_media_middleware(request: Request, next: Next) -> Response {
    let allowed = is_unproxied_loopback(&request);
    with_local_files(allowed, next.run(request)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;

    fn request(peer: Option<&str>, header: Option<&str>) -> Request {
        let mut builder = Request::builder();
        if let Some(name) = header {
            builder = builder.header(name, "203.0.113.9");
        }
        let mut request = builder.body(Body::empty()).unwrap();
        if let Some(peer) = peer {
            request
                .extensions_mut()
                .insert(ConnectInfo(peer.parse::<SocketAddr>().unwrap()));
        }
        request
    }

    #[test]
    fn only_direct_loopback_requests_may_read_local_files() {
        assert!(is_unproxied_loopback(&request(
            Some("127.0.0.1:5000"),
            None
        )));
        assert!(is_unproxied_loopback(&request(Some("[::1]:5000"), None)));
        assert!(!is_unproxied_loopback(&request(
            Some("192.168.1.50:5000"),
            None
        )));
        assert!(!is_unproxied_loopback(&request(None, None)));
        for name in FORWARDING_HEADERS {
            assert!(
                !is_unproxied_loopback(&request(Some("127.0.0.1:5000"), Some(name))),
                "{name} means the client is remote"
            );
        }
    }

    #[tokio::test]
    async fn media_sources_read_disk_only_inside_an_allowed_scope() {
        let dir = std::env::temp_dir().join(format!("agm-local-media-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tone.wav");
        std::fs::write(&file, b"RIFF----WAVE").unwrap();
        let uri = format!("file:///{}", file.display().to_string().replace('\\', "/"));

        let audio = || crate::proxy::audio::audio_part_from_source(&uri, None);
        let video = || crate::proxy::video::video_part_from_source(&uri, None);

        assert!(audio().is_none() && video().is_none());
        with_local_files(false, async {
            assert!(audio().is_none() && video().is_none());
        })
        .await;
        with_local_files(true, async {
            assert!(audio().unwrap().get("inlineData").is_some());
            assert!(video().unwrap().get("inlineData").is_some());
        })
        .await;

        let _ = std::fs::remove_dir_all(&dir);
    }
}
