//! Shared key event handlers for table components.
//!
//! Search is live: the input keeps focus while typing and the visible results
//! are filtered on every keystroke. There is no Enter-to-apply step.

use crossterm::event::{KeyCode, KeyEvent};

use crate::SearchState;
use crate::ui::table::TableListState;

/// Handle text input for an active search box.
///
/// Shared by the connection list and the file explorer so both behave the
/// same way:
/// - printable characters are appended to the query,
/// - Backspace removes the last character,
/// - Esc clears the query first, then deactivates search when it is empty.
///
/// The search state stays `On` while editing, so the input keeps focus and
/// the caller can keep filtering live. Navigation and Enter are deliberately
/// left to the caller, which lets arrow keys move through the results.
///
/// Returns `true` when the key was consumed as search input.
pub fn handle_search_input(search: &mut SearchState, key: KeyEvent) -> bool {
    if !search.is_on() {
        return false;
    }

    match key.code {
        KeyCode::Char(c) => {
            if let Some(query) = search.query_mut() {
                query.push(c);
            }
            true
        }
        KeyCode::Backspace => {
            if let Some(query) = search.query_mut() {
                query.pop();
            }
            true
        }
        KeyCode::Esc => {
            if !search.query().is_empty() {
                search.clear_query();
            } else {
                search.deactivate();
            }
            true
        }
        _ => false,
    }
}

/// Handle search-related key events for a table list.
///
/// On any query change the selection is reset to the first result so the
/// highlight always points at a row that is actually visible.
///
/// Returns `true` if the event was handled by the search input.
pub fn handle_search_keys(state: &mut TableListState, key: KeyEvent) -> bool {
    if handle_search_input(&mut state.search, key) {
        state.reset_selection();
        return true;
    }
    false
}

/// Handle navigation key events (up, down, search activation).
///
/// Processes keyboard input for navigating the table:
/// - **k** or **Up**: Scroll up (wraps to end)
/// - **j** or **Down**: Scroll down (wraps to beginning)
/// - **/**: Activate search mode and reset selection
///
/// These keys are handled even while the search input is active, so the user
/// can move through the live results without leaving the input.
///
/// # Arguments
/// * `state` - The table list state containing selection and search
/// * `key` - The keyboard event to process
/// * `list_len` - The length of the (filtered) list
///
/// # Returns
/// `true` if the event was handled, `false` otherwise
///
/// # Example
/// ```ignore
/// use termirs::ui::table::TableListState;
/// use termirs::key_event::KeyFlow;
/// use crossterm::event::KeyEvent;
///
/// let mut state = TableListState::default();
/// let key = KeyEvent::from(crossterm::event::KeyCode::Char('j'));
/// let mut app = todo!();
/// fn get_filtered_list_length() -> usize { 10 }
///
/// let len = get_filtered_list_length();
/// if handle_navigation_keys(&mut state, key, len) {
///     app.mark_redraw();
///     return KeyFlow::Continue;
/// }
/// ```
pub fn handle_navigation_keys(state: &mut TableListState, key: KeyEvent, list_len: usize) -> bool {
    match key.code {
        KeyCode::Char('k') | KeyCode::Up => {
            state.scroll_up(list_len);
            true
        }
        KeyCode::Char('j') | KeyCode::Down => {
            state.scroll_down(list_len);
            true
        }
        KeyCode::Char('/') => {
            state.search.activate();
            state.reset_selection();
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SearchState;

    fn make_key(code: KeyCode) -> KeyEvent {
        KeyEvent::from(code)
    }

    #[test]
    fn test_search_keys_char_input() {
        let mut state = TableListState {
            selected: 5,
            search: SearchState::new_on(),
        };

        assert!(handle_search_keys(&mut state, make_key(KeyCode::Char('a'))));
        assert_eq!(state.search.query(), "a");
        assert_eq!(state.selected, 0); // Reset on query change

        state.selected = 3;
        assert!(handle_search_keys(&mut state, make_key(KeyCode::Char('b'))));
        assert_eq!(state.search.query(), "ab");
        assert_eq!(state.selected, 0); // Reset again
    }

    #[test]
    fn test_search_keys_backspace() {
        let mut state = TableListState {
            selected: 5,
            search: SearchState::with_query("test".to_string()),
        };

        assert!(handle_search_keys(&mut state, make_key(KeyCode::Backspace)));
        assert_eq!(state.search.query(), "tes");
        assert_eq!(state.selected, 0);
    }

    #[test]
    fn test_search_keys_esc_clears_query() {
        let mut state = TableListState {
            selected: 5,
            search: SearchState::with_query("test".to_string()),
        };

        // First Esc clears query
        assert!(handle_search_keys(&mut state, make_key(KeyCode::Esc)));
        assert_eq!(state.search.query(), "");
        assert!(state.search.is_on()); // Still in search mode
        assert_eq!(state.selected, 0);
    }

    #[test]
    fn test_search_keys_esc_deactivates_when_empty() {
        let mut state = TableListState {
            selected: 5,
            search: SearchState::new_on(),
        };

        // Esc with empty query deactivates search
        assert!(handle_search_keys(&mut state, make_key(KeyCode::Esc)));
        assert!(state.search.is_off());
        assert_eq!(state.selected, 0);
    }

    #[test]
    fn test_search_input_leaves_navigation_and_enter_to_caller() {
        let mut search = SearchState::with_query("test".to_string());

        assert!(!handle_search_input(&mut search, make_key(KeyCode::Up)));
        assert!(!handle_search_input(&mut search, make_key(KeyCode::Down)));
        assert!(!handle_search_input(&mut search, make_key(KeyCode::Enter)));

        // Focus is unchanged: typing still goes into the same query.
        assert!(search.is_on());
        assert!(handle_search_input(
            &mut search,
            make_key(KeyCode::Char('x'))
        ));
        assert_eq!(search.query(), "testx");
    }

    #[test]
    fn test_navigation_works_while_search_is_active() {
        let mut state = TableListState {
            selected: 0,
            search: SearchState::with_query("prod".to_string()),
        };

        assert!(handle_navigation_keys(
            &mut state,
            make_key(KeyCode::Down),
            3
        ));
        assert_eq!(state.selected, 1);
        assert!(state.search.is_on(), "search input must keep focus");

        assert!(handle_navigation_keys(&mut state, make_key(KeyCode::Up), 3));
        assert_eq!(state.selected, 0);
        assert_eq!(state.search.query(), "prod");
    }

    #[test]
    fn test_search_keys_enter_is_not_consumed() {
        let mut state = TableListState {
            selected: 2,
            search: SearchState::with_query("prod".to_string()),
        };

        assert!(!handle_search_keys(&mut state, make_key(KeyCode::Enter)));
        assert!(state.search.is_on());
        assert_eq!(state.selected, 2);
    }

    #[test]
    fn test_search_keys_ignores_when_off() {
        let mut state = TableListState {
            selected: 5,
            search: SearchState::Off,
        };

        assert!(!handle_search_keys(
            &mut state,
            make_key(KeyCode::Char('a'))
        ));
        assert_eq!(state.selected, 5); // Unchanged
        assert!(state.search.is_off());
    }

    #[test]
    fn test_navigation_keys_scroll_up() {
        let mut state = TableListState {
            selected: 5,
            search: SearchState::Off,
        };

        assert!(handle_navigation_keys(
            &mut state,
            make_key(KeyCode::Char('k')),
            10
        ));
        assert_eq!(state.selected, 4);

        assert!(handle_navigation_keys(
            &mut state,
            make_key(KeyCode::Up),
            10
        ));
        assert_eq!(state.selected, 3);
    }

    #[test]
    fn test_navigation_keys_scroll_down() {
        let mut state = TableListState {
            selected: 5,
            search: SearchState::Off,
        };

        assert!(handle_navigation_keys(
            &mut state,
            make_key(KeyCode::Char('j')),
            10
        ));
        assert_eq!(state.selected, 6);

        assert!(handle_navigation_keys(
            &mut state,
            make_key(KeyCode::Down),
            10
        ));
        assert_eq!(state.selected, 7);
    }

    #[test]
    fn test_navigation_keys_wraps_correctly() {
        let mut state = TableListState {
            selected: 0,
            search: SearchState::Off,
        };

        // Scroll up from first wraps to last
        assert!(handle_navigation_keys(
            &mut state,
            make_key(KeyCode::Char('k')),
            10
        ));
        assert_eq!(state.selected, 9);

        // Scroll down from last wraps to first
        assert!(handle_navigation_keys(
            &mut state,
            make_key(KeyCode::Char('j')),
            10
        ));
        assert_eq!(state.selected, 0);
    }

    #[test]
    fn test_navigation_keys_slash_activates_search() {
        let mut state = TableListState {
            selected: 5,
            search: SearchState::Off,
        };

        assert!(handle_navigation_keys(
            &mut state,
            make_key(KeyCode::Char('/')),
            10
        ));
        assert!(state.search.is_on());
        assert_eq!(state.selected, 0); // Reset on search activation
    }

    #[test]
    fn test_navigation_keys_ignores_other_keys() {
        let mut state = TableListState {
            selected: 5,
            search: SearchState::Off,
        };

        assert!(!handle_navigation_keys(
            &mut state,
            make_key(KeyCode::Char('a')),
            10
        ));
        assert_eq!(state.selected, 5); // Unchanged
    }
}
