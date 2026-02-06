use std::future::IntoFuture;

use crate::client::Client;
use crate::request::{Output, RequestBuilder, Route};
use crate::response::ResponseFuture;
use crate::types::id::{GameId, ModId};
use crate::types::mods::Dependant;
use crate::types::List;
use crate::util::{Paginate, Paginator};

/// Get all mods depending a mod.
pub struct GetModDependants<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
}

impl<'a> GetModDependants<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId, mod_id: ModId) -> Self {
        Self {
            http,
            game_id,
            mod_id,
        }
    }
}

impl IntoFuture for GetModDependants<'_> {
    type Output = Output<List<Dependant>>;
    type IntoFuture = ResponseFuture<List<Dependant>>;

    fn into_future(self) -> Self::IntoFuture {
        let route = Route::GetModDependants {
            game_id: self.game_id,
            mod_id: self.mod_id,
        };
        match RequestBuilder::from_route(&route).empty() {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

impl<'a> Paginate<'a> for GetModDependants<'a> {
    type Output = Dependant;

    fn paged(&'a self) -> Paginator<'a, Self::Output> {
        let route = Route::GetModDependants {
            game_id: self.game_id,
            mod_id: self.mod_id,
        };
        Paginator::new(self.http, route, None)
    }
}
