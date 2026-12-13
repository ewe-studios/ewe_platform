use ewe_specs::AsyncFixture;

use crate::spec::{registered_gallery_cases, valtron, GallerySpec};
use crate::web::BrowserFixture;

type RemoteBrowser = BrowserFixture<true>;

registered_gallery_cases!(web, RemoteBrowser);
