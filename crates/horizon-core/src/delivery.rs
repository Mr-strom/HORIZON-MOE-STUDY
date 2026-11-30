/// One outstanding cumulative UI snapshot. Worker consumption never waits on UI.
#[derive(Default)]
pub struct StreamCredit {
    request_id: String,
    sent: u64,
    acknowledged: u64,
}
impl StreamCredit {
    pub fn begin(&mut self, request_id: &str) {
        self.request_id = request_id.into();
        self.sent = 0;
        self.acknowledged = 0;
    }
    pub fn reserve(&mut self, request_id: &str) -> Option<u64> {
        if self.request_id != request_id || self.sent != self.acknowledged {
            return None;
        }
        self.sent = self.sent.checked_add(1)?;
        Some(self.sent)
    }
    pub fn acknowledge(&mut self, request_id: &str, revision: u64) -> bool {
        if self.request_id != request_id || revision == 0 || revision != self.sent {
            return false;
        }
        self.acknowledged = revision;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_renderer_has_only_one_progressive_snapshot() {
        let mut credit = StreamCredit::default();
        credit.begin("one");
        assert_eq!(credit.reserve("one"), Some(1));
        for _ in 0..10000 {
            assert_eq!(credit.reserve("one"), None);
        }
        assert!(credit.acknowledge("one", 1));
        assert_eq!(credit.reserve("one"), Some(2));
    }
    #[test]
    fn stale_future_and_duplicate_acknowledgements_cannot_grant_extra_credit() {
        let mut credit = StreamCredit::default();
        credit.begin("one");
        assert_eq!(credit.reserve("one"), Some(1));
        assert!(!credit.acknowledge("other", 1));
        assert!(!credit.acknowledge("one", 2));
        assert_eq!(credit.reserve("one"), None);
        assert!(credit.acknowledge("one", 1));
        assert!(credit.acknowledge("one", 1));
        assert_eq!(credit.reserve("one"), Some(2));
        assert!(!credit.acknowledge("one", 1));
        assert_eq!(credit.reserve("one"), None);
    }
    #[test]
    fn new_request_is_independent_and_rejects_old_credit() {
        let mut credit = StreamCredit::default();
        credit.begin("one");
        credit.reserve("one");
        credit.begin("two");
        assert!(!credit.acknowledge("one", 1));
        assert_eq!(credit.reserve("one"), None);
        assert_eq!(credit.reserve("two"), Some(1));
    }
}
