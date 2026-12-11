use foundation_sandbox_release::{
    guest_archive, kernel_archive, Catalog, CatalogError, GuestArch, GuestAsset, KernelAsset,
    KernelDriver, RELEASE_FIRECRACKER_KERNEL_NAME, RELEASE_GUEST_NAME,
};

const TAG: &str = "agent_sandbox-v9.9.9";

fn staged_catalog(version: u32) -> Catalog {
    let arch = GuestArch::X86_64;
    let driver = KernelDriver::Firecracker;
    Catalog {
        presets: std::collections::BTreeMap::new(),
        version,
        release_tag: TAG.to_owned(),
        guests: vec![GuestAsset {
            name: None,
            arch,
            file: guest_archive(TAG, arch),
            sha256: "a".repeat(64),
        }],
        kernels: vec![KernelAsset {
            name: None,
            arch,
            driver,
            file: kernel_archive(TAG, driver, arch),
            sha256: "b".repeat(64),
        }],
    }
}

// WHY: Staged catalogs from the earlier preview omit logical names.
// WHAT: Version 1 metadata retains the verified recipe names.
#[test]
fn reads_legacy_catalog() {
    let body = serde_json::to_vec(&staged_catalog(1)).unwrap();
    let catalog: Catalog = serde_json::from_slice(&body).unwrap();
    assert_eq!(catalog.validate(Some(TAG)), Ok(()));
    let guest = catalog.guests[0].logical_name(1).unwrap();
    assert_eq!(guest.distribution(), "alpine");
    assert_eq!(guest.version(), "3.22.8");
    let kernel = catalog.kernels[0].logical_name(1).unwrap();
    assert_eq!(kernel.version(), "6.1.155");
    assert_eq!(
        catalog.validate_complete(TAG),
        Err(CatalogError::MissingArchive)
    );
}

// WHY: Logical reference names must never carry storage paths.
// WHAT: Version 2 requires typed names for both guest and kernel entries.
#[test]
fn requires_safe_versioned_names() {
    let mut catalog = staged_catalog(2);
    assert_eq!(
        catalog.validate(Some(TAG)),
        Err(CatalogError::InvalidGuestName)
    );
    catalog.guests[0].name = Some("ewe/../alpine:3.22.8".to_owned());
    assert_eq!(
        catalog.validate(Some(TAG)),
        Err(CatalogError::InvalidGuestName)
    );
    catalog.guests[0].name = Some(RELEASE_GUEST_NAME.to_owned());
    assert_eq!(
        catalog.validate(Some(TAG)),
        Err(CatalogError::InvalidKernelName)
    );
    catalog.kernels[0].name = Some(RELEASE_FIRECRACKER_KERNEL_NAME.to_owned());
    assert_eq!(catalog.validate(Some(TAG)), Ok(()));
}

fn full_v3_catalog() -> Catalog {
    use foundation_sandbox_release::{GUEST_ARCHITECTURES, KERNEL_DRIVERS, RELEASE_GUESTS};

    let mut catalog = staged_catalog(3);
    catalog.guests.clear();
    catalog.kernels.clear();
    for arch in GUEST_ARCHITECTURES {
        for guest in RELEASE_GUESTS {
            catalog.guests.push(GuestAsset {
                name: Some(guest.name().to_owned()),
                arch,
                file: guest.archive(TAG, arch),
                sha256: "a".repeat(64),
            });
        }
        for driver in KERNEL_DRIVERS {
            catalog.kernels.push(KernelAsset {
                name: Some(driver.release_name().to_owned()),
                arch,
                driver,
                file: kernel_archive(TAG, driver, arch),
                sha256: "b".repeat(64),
            });
        }
    }
    catalog
}

// WHY: Every release includes one verified base per guest name and architecture.
// WHAT: Version 3 accepts both guest names and rejects missing or aliased archives.
#[test]
fn multiple_guest_names_keep_distinct_archive_and_architecture_bindings() {
    use foundation_sandbox_release::ReleaseGuest;
    let mut catalog = full_v3_catalog();
    assert_eq!(catalog.validate_complete(TAG), Ok(()));
    let index = catalog
        .guests
        .iter()
        .position(|guest| guest.name.as_deref() == Some(ReleaseGuest::Python.name()))
        .expect("Python guest");
    let python = catalog.guests.remove(index);
    assert_eq!(
        catalog.validate_complete(TAG),
        Err(CatalogError::MissingArchive)
    );
    catalog.guests.push(python);
    catalog.guests[index].file = catalog.guests.last().expect("Python guest").file.clone();
    assert_eq!(
        catalog.validate(Some(TAG)),
        Err(CatalogError::InvalidArchive)
    );
}

mod preset;
