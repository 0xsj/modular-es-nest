#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Unauthenticated,
    Forbidden,
    RateLimited,
    Unavailable,
    Timeout,
    Canceled,
    Internal,
    NotFound,
    Invalid,
    Conflict,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unauthenticated => "unauthenticated",
            Self::Forbidden => "forbidden",
            Self::RateLimited => "rate_limited",
            Self::Unavailable => "unavailable",
            Self::Timeout => "timeout",
            Self::Canceled => "canceled",
            Self::Internal => "internal",
            Self::NotFound => "not_found",
            Self::Invalid => "invalid",
            Self::Conflict => "conflict",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::all()
            .iter()
            .copied()
            .find(|kind| kind.as_str() == text)
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::Unauthenticated,
            Self::Forbidden,
            Self::RateLimited,
            Self::Unavailable,
            Self::Timeout,
            Self::Canceled,
            Self::Internal,
            Self::NotFound,
            Self::Invalid,
            Self::Conflict,
        ]
    }
}
