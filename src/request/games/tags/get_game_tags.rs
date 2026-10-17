use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder, Route as Route2};
use crate::response::ResponseFuture;
use crate::types::List;
use crate::types::games::TagOption;
use crate::types::id::GameId;
use crate::util::{Paginate, Paginator};

/// Get all tags for the corresponding game, that can be applied to any of its mods.
pub struct GetGameTags<'a> {
    http: &'a Client,
    game_id: GameId,
    show_hidden_tags: Option<bool>,
}

impl<'a> GetGameTags<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId) -> Self {
        Self {
            http,
            game_id,
            show_hidden_tags: None,
        }
    }

    /// Show the hidden tags associated with the given game.
    pub const fn show_hidden_tags(mut self, value: bool) -> Self {
        self.show_hidden_tags = Some(value);
        self
    }
}

impl Route for GetGameTags<'_> {
    type Params = (GameId, Option<bool>);

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = false;

    fn params(&self) -> Self::Params {
        (self.game_id, self.show_hidden_tags)
    }

    fn path((game_id, show_hidden_tags): &Self::Params) -> impl fmt::Display {
        fmt::from_fn(move |f| {
            path!(f; "/games/", game_id, "/tags", {
                if let Some(show_hidden_tags) = show_hidden_tags {
                    f.write_str("?show_hidden_tags=")?;
                    fmt::Display::fmt(show_hidden_tags, f)?;
                }
            })
        })
    }
}

impl IntoFuture for GetGameTags<'_> {
    type Output = Output<List<TagOption>>;
    type IntoFuture = ResponseFuture<List<TagOption>>;

    fn into_future(self) -> Self::IntoFuture {
        match RequestBuilder::from_route2::<Self>(self.params()).empty() {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

impl<'a> Paginate<'a> for GetGameTags<'a> {
    type Output = TagOption;

    fn paged(&'a self) -> Paginator<'a, Self::Output> {
        let route = Route2::GetGameTags {
            game_id: self.game_id,
            show_hidden_tags: self.show_hidden_tags,
        };

        Paginator::new(self.http, route, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetGameTags<'_>;
        params(GameId::new(1), Some(true))
        route(GetGameTags { game_id: GameId::new(1), show_hidden_tags: Some(true) })
        path("/games/1/tags?show_hidden_tags=true")
    }
}
