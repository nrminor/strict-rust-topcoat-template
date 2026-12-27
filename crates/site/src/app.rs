use greeting::greet;
use topcoat::{
    Result,
    asset::asset,
    context::Cx,
    router::{Router, RouterBuilder, Slot, layout, page},
    view::{View, view},
};

/// Register both pages under the root layout.
pub fn routes() -> RouterBuilder {
    Router::builder().layout(root).page(home).page(about)
}

#[layout("/")]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Greetings"</title>
                <link rel="stylesheet" href=(asset!("styles.css"))>
                topcoat::dev::script()
            </head>
            <body><main>(slot)</main></body>
        </html>
    })
}

#[page("/")]
async fn home(cx: &Cx) -> Result<impl View> {
    let greeting = greet("Ada").unwrap_or_default();
    Ok(view! {
        <h1>(greeting)</h1>
        <a href="/about">"About this example"</a>
    })
}

#[page("/about")]
async fn about(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <h1>"About"</h1>
        <p>"Topcoat renders both pages with the same layout."</p>
        <a href="/">"Home"</a>
    })
}

#[cfg(test)]
mod tests {
    use topcoat::router::Path;

    use super::routes;

    #[test]
    fn both_navigation_destinations_are_registered() {
        let router = routes().build();
        for path in [Path::ROOT, Path::new("/about")] {
            assert!(
                router.routes().any(|route| route.path() == path),
                "missing {path}"
            );
        }
    }
}
