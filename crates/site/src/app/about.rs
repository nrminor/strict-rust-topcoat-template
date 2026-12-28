use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, view},
};

#[page]
async fn about(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <h1>"About"</h1>
        <p>"Topcoat renders both pages with the same layout."</p>
        <a href="/">"Home"</a>
    })
}
