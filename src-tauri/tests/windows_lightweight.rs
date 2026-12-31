#![cfg(target_os = "windows")]

#[path = "../src/modules/lightweight.rs"]
mod lightweight;

use std::{
    thread,
    time::{Duration, Instant},
};

use tauri::Manager;

const FALLBACK_DELAY: Duration = Duration::from_secs(3);
const EARLY_CHECK: Duration = Duration::from_millis(2_500);
const TEST_TIMEOUT: Duration = Duration::from_secs(7);
const WEBVIEW_URL_TIMEOUT: Duration = Duration::from_secs(5);

#[allow(deprecated)]
fn pump(app: &mut tauri::App<tauri::Wry>) {
    app.run_iteration(|_, event| {
        // Keep the host alive when the last window is destroyed, as in tray mode.
        if let tauri::RunEvent::ExitRequested {
            code: None, api, ..
        } = event
        {
            api.prevent_exit();
        }
    });
}

#[test]
#[ignore = "requires a Windows WebView2 desktop host; run explicitly in opt-in CI"]
fn destroyed_main_window_is_rebuilt_and_backend_fallback_shows_it() {
    let mut app = tauri::Builder::default()
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::all()
                        .difference(tauri_plugin_window_state::StateFlags::VISIBLE),
                )
                .skip_initial_state("main")
                .build(),
        )
        .any_thread()
        .build(tauri::generate_context!(
            "tests/fixtures/lightweight/tauri.conf.json"
        ))
        .expect("isolated Tauri host should build");

    // This runs the real desktop runtime setup and creates the fixture's hidden WebView2 window.
    pump(&mut app);

    let app_handle = app.handle().clone();
    let initial_window = app_handle
        .get_webview_window("main")
        .expect("fixture should create the main window");
    let url_deadline = Instant::now() + WEBVIEW_URL_TIMEOUT;
    let initial_url = loop {
        pump(&mut app);
        let url = initial_window
            .url()
            .expect("WebView2 should expose its URL");
        if url
            .host_str()
            .is_some_and(|host| host.ends_with(".localhost"))
        {
            break url;
        }
        if Instant::now() >= url_deadline {
            panic!(
                "WebView2 stayed on a non-Tauri URL for {} ms: {url}",
                WEBVIEW_URL_TIMEOUT.as_millis()
            );
        }
        thread::sleep(Duration::from_millis(25));
    };
    println!("initial WebView URL: {initial_url}");
    assert!(
        !initial_window
            .is_visible()
            .expect("read initial visibility"),
        "the fixture must not call frontend show"
    );

    // Exercise the repository's real lightweight transition, not a copied destroy operation.
    lightweight::enter_lightweight_mode(&app_handle)
        .expect("production lightweight transition should destroy the window");
    drop(initial_window);
    let destroy_deadline = Instant::now() + WEBVIEW_URL_TIMEOUT;
    loop {
        pump(&mut app);
        if app_handle.get_webview_window("main").is_none() {
            break;
        }
        assert!(
            Instant::now() < destroy_deadline,
            "enter_lightweight_mode should remove the main WebViewWindow"
        );
        thread::sleep(Duration::from_millis(25));
    }

    let rebuilt_window = lightweight::exit_lightweight_mode(&app_handle)
        .expect("production lightweight exit should rebuild the main window");
    let fallback_started = Instant::now();
    assert!(
        !rebuilt_window
            .is_visible()
            .expect("read rebuilt visibility before fallback"),
        "rebuilt window must remain hidden until frontend or backend fallback shows it"
    );

    // The blank fixture has no frontend show path. Prove the backend does not show early.
    while fallback_started.elapsed() < EARLY_CHECK {
        pump(&mut app);
        assert!(
            !rebuilt_window.is_visible().expect("read early visibility"),
            "backend fallback showed the window before the 3-second guard"
        );
        thread::sleep(Duration::from_millis(25));
    }

    println!(
        "rebuilt window still hidden at {} ms",
        EARLY_CHECK.as_millis()
    );
    let deadline = fallback_started + TEST_TIMEOUT;
    let mut first_visible_at = None;
    while Instant::now() < deadline {
        pump(&mut app);
        if rebuilt_window
            .is_visible()
            .expect("read fallback visibility")
        {
            first_visible_at.get_or_insert_with(Instant::now);
            if !rebuilt_window
                .is_minimized()
                .expect("read fallback minimized state")
            {
                break;
            }
        }
        thread::sleep(Duration::from_millis(25));
    }

    let first_visible_at =
        first_visible_at.expect("backend fallback should show the rebuilt window");
    let elapsed = first_visible_at.duration_since(fallback_started);
    println!(
        "backend fallback visible after {} ms; minimized={}",
        elapsed.as_millis(),
        rebuilt_window
            .is_minimized()
            .expect("read final minimized state")
    );
    assert!(
        elapsed >= EARLY_CHECK,
        "fallback displayed too early: {} ms (expected about {} ms)",
        elapsed.as_millis(),
        FALLBACK_DELAY.as_millis()
    );
    assert!(
        elapsed <= TEST_TIMEOUT,
        "fallback exceeded the test deadline: {} ms",
        elapsed.as_millis()
    );
    assert!(
        !rebuilt_window
            .is_minimized()
            .expect("read final minimized state"),
        "backend fallback must leave the rebuilt window non-minimized"
    );

    rebuilt_window
        .hide()
        .expect("hide the isolated window after assertions");
    app.cleanup_before_exit();
}
