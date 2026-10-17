use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::games::Game;
use crate::types::id::GameId;

/// Get a game.
pub struct GetGame<'a> {
    http: &'a Client,
    id: GameId,
    show_hidden_tags: Option<bool>,
}

impl<'a> GetGame<'a> {
    pub(crate) const fn new(http: &'a Client, id: GameId) -> Self {
        Self {
            http,
            id,
            show_hidden_tags: None,
        }
    }

    /// Show the hidden tags associated with the given game.
    pub const fn show_hidden_tags(mut self, value: bool) -> Self {
        self.show_hidden_tags = Some(value);
        self
    }
}

impl Route for GetGame<'_> {
    type Params = (GameId, Option<bool>);

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = false;

    fn params(&self) -> Self::Params {
        (self.id, self.show_hidden_tags)
    }

    fn path((game_id, show_hidden_tags): &Self::Params) -> impl fmt::Display {
        fmt::from_fn(move |f| {
            path!(f; "/games/", game_id, {
                if let Some(show_hidden_tags) = show_hidden_tags {
                    f.write_str("?show_hidden_tags=")?;
                    fmt::Display::fmt(show_hidden_tags, f)?;
                }
            })
        })
    }
}

impl IntoFuture for GetGame<'_> {
    type Output = Output<Game>;
    type IntoFuture = ResponseFuture<Game>;

    fn into_future(self) -> Self::IntoFuture {
        match RequestBuilder::from_route2::<Self>(self.params()).empty() {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetGame<'_>;
        params(GameId::new(1), Some(true))
        route(GetGame { id: GameId::new(1), show_hidden_tags: Some(true) })
        path("/games/1?show_hidden_tags=true")
    }

    #[test]
    fn path2() {
        let params = (GameId::new(1), None);

        assert_eq!(GetGame::path(&params).to_string(), "/games/1");
    }
}
