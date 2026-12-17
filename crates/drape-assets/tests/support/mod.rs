//! In-memory glTF fixtures for importer tests.
//!
//! Each test builds exactly the document it needs, so expectations stay next
//! to the data that produces them and no binary assets are checked in.

#![allow(dead_code)] // each test binary uses a different subset

mod base64;
mod fixture;

pub use fixture::GltfFixture;
