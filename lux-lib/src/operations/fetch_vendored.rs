use std::path::Path;

use bon::Builder;
use itertools::Itertools;
use path_slash::PathExt;
use thiserror::Error;
use walkdir::WalkDir;

use crate::{
    operations::RemoteRockDownload,
    package::{PackageReq, PackageSpec},
    progress::{Progress, ProgressBar},
};

/// Fetch a vendored rock from `<vendor_dir>`
#[derive(Builder)]
#[builder(start_fn = new, finish_fn(name = _build, vis = ""))]
pub(crate) struct FetchVendored<'a> {
    vendor_dir: &'a Path,
    package: &'a PackageReq,
    progress: &'a Progress<ProgressBar>,
}

#[derive(Error, Debug)]
pub(crate) enum FetchVendoredError {
    #[error("could not find a vendored package that matches {0} in vendor directory {1}.")]
    PackageNotFound(PackageReq, String),
}

impl<State> FetchVendoredBuilder<'_, State>
where
    State: fetch_vendored_builder::State + fetch_vendored_builder::IsComplete,
{
    pub async fn fetch_vendored_rock(self) -> Result<RemoteRockDownload, FetchVendoredError> {
        do_fetch_vendored_rock(self._build()).await
    }
}

async fn do_fetch_vendored_rock(
    args: FetchVendored<'_>,
) -> Result<RemoteRockDownload, FetchVendoredError> {
    let package_spec = find_package(args.vendor_dir, args.package).ok_or_else(|| {
        FetchVendoredError::PackageNotFound(
            args.package.clone(),
            args.vendor_dir.to_slash_lossy().to_string(),
        )
    })?;
    // Check if
    // - rockspec + source directory exist -> RockspecOnly with source: Local and source_url: Some(RemotePackageSourceUrl::File)
    // - rockspec + binary rock exists -> BinaryRock

    todo!("find rocks in vendor_dir and use first match to provide `RemoteRockDownload`s")
}

fn find_package(vendor_dir: &Path, package: &PackageReq) -> Option<PackageSpec> {
    WalkDir::new(vendor_dir)
        .into_iter()
        .filter_map(|file| file.ok())
        .filter_map(|file| {
            let mut file = file.path().to_path_buf();
            file.set_extension("");
            let file_name = file.file_name().unwrap_or_default();
            let package_req = PackageReq::parse(&file_name.to_string_lossy()).ok()?;
            let package_spec = package_req.try_into().ok()?;
            if package.matches(&package_spec) {
                Some(package_spec)
            } else {
                None
            }
        })
        .sorted_by(|a, b| Ord::cmp(b.version(), a.version()))
        .collect_vec()
        .first()
        .cloned()
}
