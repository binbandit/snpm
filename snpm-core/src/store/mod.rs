mod archive;
mod cache_index;
mod ensure;
mod fetch;
mod filesystem;
mod integrity;
mod limits;
mod local;
mod metadata;
mod provenance;
mod remote;

pub(crate) use cache_index::{
    StoreResidencyIndexView, load_store_residency_index_lossy, persist_store_residency_index,
};
pub use ensure::{ensure_package, ensure_package_with_offline};
pub use filesystem::package_root_dir;
pub(crate) use limits::{
    acquire_store_task_permit, registry_task_concurrency, store_task_concurrency,
};
pub(crate) use metadata::{
    PACKAGE_METADATA_FILE, read_package_filesystem_shape_lossy, read_package_metadata_lossy,
};
pub(in crate::store) use metadata::{persist_package_metadata, read_store_package_metadata_lossy};
pub(crate) use provenance::{StoreEntry, classify_store_entry};
