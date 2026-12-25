const FIRST_ALERT_LEVEL: u8 = 10;
const ALERT_STEP: u8 = 20;
const MAX_ALERT_LEVEL: u8 = 100;

#[derive(Debug, PartialEq)]
pub enum NodeState {
    Inactive,
    Alert(u8),
    Locked(String),
}

pub struct GuardNode {
    pub id: String,
    pub state: NodeState,
}

impl GuardNode {
    pub fn escalate(&mut self) {
        match &mut self.state {
            NodeState::Inactive => self.state = NodeState::Alert(FIRST_ALERT_LEVEL),
            NodeState::Alert(level) => {
                *level = level.saturating_add(ALERT_STEP).min(MAX_ALERT_LEVEL);
            }
            NodeState::Locked(_) => {}
        }
    }

    pub fn lock(&mut self, code: String) {
        match self.state {
            NodeState::Inactive | NodeState::Alert(_) | NodeState::Locked(_) => {
                self.state = NodeState::Locked(code);
            }
        }
    }
}

pub fn describe(node: &GuardNode) -> String {
    match &node.state {
        NodeState::Inactive => format!("Вузол {} неактивний", node.id),
        NodeState::Alert(level) => {
            format!("Вузол {} активний, рівень тривоги {level}", node.id)
        }
        NodeState::Locked(code) => {
            format!("Вузол {} заблокований, код інциденту {code}", node.id)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(state: NodeState) -> GuardNode {
        GuardNode {
            id: String::from("N-01"),
            state,
        }
    }

    #[test]
    fn describe_reports_state() {
        assert_eq!(
            describe(&node(NodeState::Inactive)),
            "Вузол N-01 неактивний"
        );
        assert_eq!(
            describe(&node(NodeState::Alert(40))),
            "Вузол N-01 активний, рівень тривоги 40"
        );
        assert_eq!(
            describe(&node(NodeState::Locked(String::from("INC-7")))),
            "Вузол N-01 заблокований, код інциденту INC-7"
        );
    }

    #[test]
    fn escalate_activates_inactive_node() {
        let mut node = node(NodeState::Inactive);
        node.escalate();
        assert_eq!(node.state, NodeState::Alert(10));
    }

    #[test]
    fn escalate_raises_alert_up_to_limit() {
        let mut node = node(NodeState::Alert(70));
        node.escalate();
        assert_eq!(node.state, NodeState::Alert(90));
        node.escalate();
        assert_eq!(node.state, NodeState::Alert(100));
        node.escalate();
        assert_eq!(node.state, NodeState::Alert(100));
    }

    #[test]
    fn escalate_keeps_locked_node_locked() {
        let mut node = node(NodeState::Locked(String::from("INC-7")));
        node.escalate();
        assert_eq!(node.state, NodeState::Locked(String::from("INC-7")));
    }

    #[test]
    fn lock_works_from_every_state() {
        for state in [
            NodeState::Inactive,
            NodeState::Alert(50),
            NodeState::Locked(String::from("INC-1")),
        ] {
            let mut node = node(state);
            node.lock(String::from("INC-2"));
            assert_eq!(node.state, NodeState::Locked(String::from("INC-2")));
        }
    }
}
