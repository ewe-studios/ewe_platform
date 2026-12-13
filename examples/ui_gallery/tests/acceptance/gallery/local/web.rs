use ewe_specs::AsyncFixture;

use crate::infra::drivers::web::BrowserFixture;
use crate::spec::{registered_gallery_cases, valtron, GallerySpec};

type LocalBrowser = BrowserFixture<false>;

registered_gallery_cases!(web, LocalBrowser);
