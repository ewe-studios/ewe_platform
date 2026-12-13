use ewe_specs::AsyncFixture;

use crate::spec::{registered_gallery_cases, valtron, GallerySpec};
use crate::web::BrowserFixture;

type LocalBrowser = BrowserFixture<false>;

registered_gallery_cases!(web, LocalBrowser);
