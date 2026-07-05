use std::cell::RefCell;
use std::rc::Rc;

use super::actions::ChoreoMainAction;
use super::messages::CloseDialogCommand;
use super::messages::ShowDialogCommand;
use super::reducer::reduce_with_behaviors;
use super::state::ChoreoMainState;

#[derive(Clone)]
pub struct ChoreoMainStore {
    state: Rc<RefCell<ChoreoMainState>>,
}

impl ChoreoMainStore {
    #[must_use]
    pub fn new(state: ChoreoMainState) -> Self {
        Self {
            state: Rc::new(RefCell::new(state)),
        }
    }

    #[must_use]
    pub fn with_default_state() -> Self {
        Self::new(ChoreoMainState::default())
    }

    pub fn dispatch(&self, action: ChoreoMainAction) {
        reduce_with_behaviors(&mut self.state.borrow_mut(), action);
    }

    pub fn show_dialog(&self, command: ShowDialogCommand) {
        super::ShowDialogBehavior::apply(&mut self.state.borrow_mut(), command);
    }

    pub fn hide_dialog(&self, command: CloseDialogCommand) {
        super::HideDialogBehavior::apply(&mut self.state.borrow_mut(), command);
    }

    #[must_use]
    pub fn state(&self) -> Rc<RefCell<ChoreoMainState>> {
        Rc::clone(&self.state)
    }

    #[must_use]
    pub fn snapshot(&self) -> ChoreoMainState {
        self.state.borrow().clone()
    }
}
