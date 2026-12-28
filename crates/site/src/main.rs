//! Serve HTML pages with Topcoat.

use std::io;

use topcoat::asset::{AssetBundle, RouterBuilderAssetExt};

#[tokio::main]
async fn main() -> io::Result<()> {
    let router = site::routes().assets(AssetBundle::load()?).build();
    topcoat::start(router).await
}
