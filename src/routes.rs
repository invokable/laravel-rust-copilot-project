use laravel::prelude::*;

pub fn web(route: &mut Router) {
    // This project exists to verify the copilot:ask console command on
    // Laravel Cloud; the web side only answers a plain text greeting.
    route.get("/", async || "laravel-rust-copilot-project");
}
