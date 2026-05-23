#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod db;

use app::TodoApp;
use db::Database;

// ═══════════════════════════════════════════════════════════════════════
//  Native desktop entry point
// ═══════════════════════════════════════════════════════════════════════

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let db = Database::open("todos.db").expect("failed to open todos.db");

    eframe::run_native(
        "Todo App",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(TodoApp::new(db)))),
    )
}

// ═══════════════════════════════════════════════════════════════════════
//  WebAssembly entry point
// ═══════════════════════════════════════════════════════════════════════

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    // eframe on wasm needs an async context for start().
    wasm_bindgen_futures::spawn_local(async {
        let db = match init_opfs_db().await {
            Ok(db) => {
                web_sys::console::log_1(&"OPFS VFS installed — data will persist.".into());
                db
            }
            Err(e) => {
                let msg = format!("OPFS unavailable ({e}), falling back to in-memory DB");
                web_sys::console::warn_1(&msg.into());
                Database::open_in_memory().expect("in-memory DB failed")
            }
        };

        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("the_canvas_id"))
            .expect("could not find canvas#the_canvas_id");
        let canvas: web_sys::HtmlCanvasElement = canvas
            .dyn_into()
            .expect("the_canvas_id is not a <canvas>");

        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(move |_cc| Ok(Box::new(TodoApp::new(db)))),
            )
            .await
            .expect("failed to start eframe");
    });
}

/// Install the OPFS SAH-pool VFS as the *default* VFS, then open the database
/// through it.  The SAH-pool VFS stores the SQLite pages inside the browser's
/// Origin Private File System — data survives page reloads and even browser
/// restarts, just like a real file on disk.
#[cfg(target_arch = "wasm32")]
async fn init_opfs_db() -> Result<Database, Box<dyn std::error::Error>> {
    use sqlite_wasm_rs::sahpool_vfs::{install as install_opfs_sahpool, OpfsSAHPoolCfg};

    // `true` = register as the default VFS so Connection::open() uses it.
    install_opfs_sahpool(&OpfsSAHPoolCfg::default(), true).await?;

    let db = Database::open("todos.db")?;
    Ok(db)
}
