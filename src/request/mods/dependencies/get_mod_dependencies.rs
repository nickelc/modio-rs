use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder, Route as Route2};
use crate::response::ResponseFuture;
use crate::types::List;
use crate::types::id::{GameId, ModId};
use crate::types::mods::Dependency;
use crate::util::{Paginate, Paginator};

/// Get all dependencies a mod has selected.
pub struct GetModDependencies<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    recursive: Option<bool>,
}

impl<'a> GetModDependencies<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId, mod_id: ModId) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            recursive: None,
        }
    }
}

impl Route for GetModDependencies<'_> {
    type Params = (GameId, ModId, Option<bool>);

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = false;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id, self.recursive)
    }

    fn path((game_id, mod_id, recursive): &Self::Params) -> impl fmt::Display {
        fmt::from_fn(move |f| {
            path!(f; "/games/", game_id, "/mods/", mod_id, "/dependencies", {
                if let Some(recursive) = recursive {
                    f.write_str("?recursive=")?;
                    fmt::Display::fmt(recursive, f)?;
                }
            })
        })
    }
}

impl IntoFuture for GetModDependencies<'_> {
    type Output = Output<List<Dependency>>;
    type IntoFuture = ResponseFuture<List<Dependency>>;

    fn into_future(self) -> Self::IntoFuture {
        match RequestBuilder::from_route2::<Self>(self.params()).empty() {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

impl<'a> Paginate<'a> for GetModDependencies<'a> {
    type Output = Dependency;

    fn paged(&'a self) -> Paginator<'a, Self::Output> {
        let route = Route2::GetModDependencies {
            game_id: self.game_id,
            mod_id: self.mod_id,
            recursive: self.recursive,
        };
        Paginator::new(self.http, route, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetModDependencies<'_>;
        params(GameId::new(1), ModId::new(2), Some(true))
        route(GetModDependencies {
            game_id: GameId::new(1),
            mod_id: ModId::new(2),
            recursive: Some(true),
        })
        path("/games/1/mods/2/dependencies?recursive=true")
    }
}
