use topcoat::{
    Result,
    asset::asset,
    context::Cx,
    router::{RouterBuilder, Slot, layout, module_router, page},
    view::{View, view},
};

/// Register both pages under the root layout.
#[must_use]
pub fn routes() -> RouterBuilder {
    module_router!()
}

#[layout]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Welcome to Topcoat"</title>
                <link rel="stylesheet" href=(asset!("styles.css"))>
                topcoat::dev::script()
            </head>
            <body><main>(slot)</main></body>
        </html>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <h1>"Welcome to Topcoat"</h1>
        <p>"Edit this page and save to see your changes."</p>
        <a href="/about">"About this example"</a>
    })
}

mod about;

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
