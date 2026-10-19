//! Typed request builders for the different endpoints.

use crate::error::Error;
use crate::response::Response;

use self::body::Body;
pub(crate) use self::builder::RequestBuilder;
pub(crate) use self::route::Route;
use self::util::ArrayParams;

pub use self::filter::Filter;
pub use self::submit_report::SubmitReport;

pub(crate) mod body;
mod builder;
mod multipart;
#[macro_use]
pub(crate) mod route;
mod routing;
mod submit_report;
mod util;

pub mod auth;
#[macro_use]
pub mod filter;
pub mod files;
pub mod games;
pub mod mods;
pub mod user;

pub(crate) type Request = http::Request<Body>;
pub(crate) type Output<T> = Result<Response<T>, Error>;

#[derive(Clone, Copy, Debug)]
pub(crate) struct TokenRequired(pub bool);
