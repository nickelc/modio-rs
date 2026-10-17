use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Filter, Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::List;
use crate::types::id::{GameId, ModId};
use crate::types::mods::TeamMember;

/// Get all users that are part of a mod team.
pub struct GetModTeamMembers<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    filter: Option<Filter>,
}

impl<'a> GetModTeamMembers<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId, mod_id: ModId) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            filter: None,
        }
    }

    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = Some(filter);
        self
    }
}

impl Route for GetModTeamMembers<'_> {
    type Params = (GameId, ModId);

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = false;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id)
    }

    fn path((game_id, mod_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/team")
    }
}

impl IntoFuture for GetModTeamMembers<'_> {
    type Output = Output<List<TeamMember>>;
    type IntoFuture = ResponseFuture<List<TeamMember>>;

    fn into_future(self) -> Self::IntoFuture {
        let mut builder = RequestBuilder::from_route2::<Self>(self.params());
        if let Some(filter) = self.filter {
            builder = builder.filter(filter);
        }
        match builder.empty() {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetModTeamMembers<'_>;
        params(GameId::new(1), ModId::new(2))
        route(GetModTeamMembers { game_id: GameId::new(1), mod_id: ModId::new(2) })
        path("/games/1/mods/2/team")
    }
}
