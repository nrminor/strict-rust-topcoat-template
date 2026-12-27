//! Serve HTML pages with Topcoat.

use std::io;

use topcoat::asset::{AssetBundle, RouterBuilderAssetExt};

mod app;

#[tokio::main]
async fn main() -> io::Result<()> {
    let router = app::routes().assets(AssetBundle::load()?).build();
    topcoat::start(router).await
}
