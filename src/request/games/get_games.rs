use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Filter, Output, RequestBuilder, Route as Route2};
use crate::response::ResponseFuture;
use crate::types::List;
use crate::types::games::Game;
use crate::util::{Paginate, Paginator};

/// Get all games.
pub struct GetGames<'a> {
    http: &'a Client,
    show_hidden_tags: Option<bool>,
    filter: Option<Filter>,
}

impl<'a> GetGames<'a> {
    pub(crate) const fn new(http: &'a Client) -> Self {
        Self {
            http,
            show_hidden_tags: None,
            filter: None,
        }
    }

    /// Show the hidden tags associated with the given game.
    pub const fn show_hidden_tags(mut self, value: bool) -> Self {
        self.show_hidden_tags = Some(value);
        self
    }

    /// Set the filter for the request.
    ///
    /// See [Filters and sorting](super::filters).
    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = Some(filter);
        self
    }
}

impl Route for GetGames<'_> {
    type Params = Option<bool>;

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = false;

    fn params(&self) -> Self::Params {
        self.show_hidden_tags
    }

    fn path(show_hidden_tags: &Self::Params) -> impl fmt::Display {
        fmt::from_fn(move |f| {
            path!(f; "/games", {
                if let Some(show_hidden_tags) = show_hidden_tags {
                    f.write_str("?show_hidden_tags=")?;
                    fmt::Display::fmt(show_hidden_tags, f)?;
                }
            })
        })
    }
}

impl IntoFuture for GetGames<'_> {
    type Output = Output<List<Game>>;
    type IntoFuture = ResponseFuture<List<Game>>;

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

impl<'a> Paginate<'a> for GetGames<'a> {
    type Output = Game;

    fn paged(&'a self) -> Paginator<'a, Self::Output> {
        let route = Route2::GetGames {
            show_hidden_tags: self.show_hidden_tags,
        };
        Paginator::new(self.http, route, self.filter.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetGames<'_>;
        params(Some(true))
        route(GetGames { show_hidden_tags: Some(true) })
        path("/games?show_hidden_tags=true")
    }
}
