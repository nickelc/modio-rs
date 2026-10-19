use std::fmt;

use http::Method;

use crate::request::RequestBuilder;
use crate::types::id::{GameId, UserId};

macro_rules! path {
    ($($pieces:tt)*) => { internal_path!(@start $($pieces)*)};
}

macro_rules! internal_path {
    (@start $f:ident; $first:tt $(, $tail:tt)*) => ({
        internal_path!(@munch $f; [$first] [$(, $tail)*])
    });
    (@start $first:tt $(, $tail:tt)*) => ({
        std::fmt::from_fn(|f| internal_path!(@start f; $first $(, $tail)*))
    });
    (@munch $f:ident; [$curr:tt] [, $next:tt $(, $tail:tt)*]) => ({
        internal_path!(@segment $f; $curr);
        internal_path!(@munch $f; [$next] [$(, $tail)*])
    });
    (@munch $f:ident; [$curr:tt] []) => ({
        internal_path!(@segment $f; $curr);
        Ok(())
    });
    (@segment $f:ident; $s:literal) => (
        $f.write_str($s)?;
    );
    (@segment $f:ident; $v:ident) => (
        std::fmt::Display::fmt($v, $f)?;
    );
    (@segment $f:ident; $block:block) => (
        $block
    );
}

#[cfg(test)]
macro_rules! route_test {
    (params($($params:tt)*)) => { ($($params)*) };
    (route($($Variant:tt)+)) => { $crate::request::routing::Route::$($Variant)+ };
    ($Type:ty; params($($params:tt)*) route($($route:tt)+) path($path:literal)) => {
        #[test]
        fn route() {
            let params = route_test!(params($($params)*));
            let route = route_test!(route($($route)*));
            let $crate::request::routing::Parts {
                method,
                path,
                token_required,
                ..
            } = route.into_parts();

            assert_eq!(<$Type>::METHOD, method);
            assert_eq!(<$Type>::TOKEN_REQUIRED, token_required);
            assert_eq!(<$Type>::path(&params).to_string(), path.to_string());
        }

        #[test]
        fn path() {
            let params = route_test!(params($($params)*));
            assert_eq!(<$Type>::path(&params).to_string(), $path);
        }
    };
}

pub trait Route {
    type Params;

    const METHOD: Method;
    const TOKEN_REQUIRED: bool;

    fn params(&self) -> Self::Params;

    fn path(params: &Self::Params) -> impl fmt::Display;

    fn as_parts(&self) -> Parts
    where
        <Self as Route>::Params: Params,
    {
        let params = self.params();
        let path = Self::path(&params).to_string();
        let method = Self::METHOD;
        let token_required = Self::TOKEN_REQUIRED;
        let game_id = params.game();

        Parts {
            path,
            method,
            token_required,
            game_id,
        }
    }

    #[inline]
    fn create_request(&self) -> RequestBuilder
    where
        Self: Sized,
        <Self as Route>::Params: Params,
    {
        let parts = self.as_parts();
        RequestBuilder::from_parts(&parts)
    }
}

pub struct Parts {
    pub path: String,
    pub method: Method,
    pub token_required: bool,
    pub game_id: Option<GameId>,
}

pub trait Params {
    fn game(&self) -> Option<GameId>;
}

impl Params for () {
    fn game(&self) -> Option<GameId> {
        None
    }
}

impl Params for Option<bool> {
    fn game(&self) -> Option<GameId> {
        None
    }
}

impl Params for GameId {
    fn game(&self) -> Option<GameId> {
        Some(*self)
    }
}

impl Params for UserId {
    fn game(&self) -> Option<GameId> {
        None
    }
}

impl<T2> Params for (GameId, T2) {
    fn game(&self) -> Option<GameId> {
        Some(self.0)
    }
}

impl<T2> Params for &(GameId, T2) {
    fn game(&self) -> Option<GameId> {
        Some(self.0)
    }
}

impl<T2, T3> Params for (GameId, T2, T3) {
    fn game(&self) -> Option<GameId> {
        Some(self.0)
    }
}
