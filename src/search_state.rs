/// Represents the state of a search operation.
///
/// Search is always live: while the input is active, every keystroke
/// immediately filters the visible results. There is no separate "apply"
/// step, so `Off` and `On` are the only states.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SearchState {
    /// Search is inactive; no filter is applied.
    #[default]
    Off,
    /// Search input is active and its query filters the results live.
    On { query: String },
}

impl SearchState {
    /// Create a new active search with an empty query.
    pub fn new_on() -> Self {
        Self::On {
            query: String::new(),
        }
    }

    /// Create a new active search with the given query.
    pub fn with_query(query: String) -> Self {
        Self::On { query }
    }

    /// Check if the search input is active.
    pub fn is_on(&self) -> bool {
        matches!(self, Self::On { .. })
    }

    /// Check if search is inactive.
    pub fn is_off(&self) -> bool {
        matches!(self, Self::Off)
    }

    /// Get the current query, or an empty string when search is off.
    pub fn query(&self) -> &str {
        match self {
            Self::Off => "",
            Self::On { query } => query.as_str(),
        }
    }

    /// Get a mutable reference to the query while the input is active.
    pub fn query_mut(&mut self) -> Option<&mut String> {
        match self {
            Self::Off => None,
            Self::On { query } => Some(query),
        }
    }

    /// Activate search with an empty query.
    pub fn activate(&mut self) {
        *self = Self::On {
            query: String::new(),
        };
    }

    /// Deactivate search completely, clearing the query and its filter.
    pub fn deactivate(&mut self) {
        *self = Self::Off;
    }

    /// Clear the query but keep the input focused.
    pub fn clear_query(&mut self) {
        if let Self::On { query } = self {
            query.clear();
        }
    }
}
