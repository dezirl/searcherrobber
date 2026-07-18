pub mod bridge;
pub mod scripts;
pub mod webview;

pub use webview::{apply_to_vacancy, is_logged_in, open_login_window, scrape_description, scrape_listing};
