//! App crate exercising cross-crate use resolution.

use fixture_api::Widget;
use fixture_api::Widget as WidgetAlias;
use fixture_api::Mode as CoreMode;
use fixture_api::ExportedShape;
use fixture_api::model::{Shape, inner::{Leaf}};
use fixture_api::model::{self, Missing};
use fixture_api::nested::*;
pub use fixture_api::Draw;
pub use fixture_api::{LIMIT as CORE_LIMIT};
use fixture_api::*;
use fixture_api::nope::Thing;
use serde::Serialize;
use std::collections::HashMap;

pub fn consume(_: CoreMode, _: Shape, _: Leaf) {}
