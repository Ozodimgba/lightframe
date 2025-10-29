use crate::runtime::runtime::FunctionID;
use crate::source::Event;
use dashmap::DashMap;

pub struct StreamRouter {
    account_subs: DashMap<String, Vec<FunctionID>>,
    #[allow(dead_code)]
    program_subs: DashMap<String, Vec<FunctionID>>,
    custom_subs: DashMap<String, Vec<FunctionID>>,
}

impl StreamRouter {
    pub fn new() -> Self {
        Self {
            account_subs: DashMap::new(),
            program_subs: DashMap::new(),
            custom_subs: DashMap::new(),
        }
    }

    pub fn subscribe_account(&self, account: String, func_id: FunctionID) {
        self.account_subs
            .entry(account)
            .or_insert_with(Vec::new)
            .push(func_id);
    }

    pub fn subscribe_custom(&self, event_type: String, func_id: FunctionID) {
        self.custom_subs
            .entry(event_type)
            .or_insert_with(Vec::new)
            .push(func_id);
    }

    pub fn route(&self, event: &Event) -> Vec<FunctionID> {
        match event {
            Event::AccountUpdate { pubkey, .. } => self
                .account_subs
                .get(pubkey)
                .map(|v| v.value().clone())
                .unwrap_or_default(),
            Event::Custom { event_type, .. } => self
                .custom_subs
                .get(event_type)
                .map(|v| v.value().clone())
                .unwrap_or_default(),
            _ => vec![],
        }
    }

    pub fn unsubscribe_function(&self, func_id: &FunctionID) {
        self.account_subs.retain(|_, funcs| {
            funcs.retain(|f| f != func_id);
            !funcs.is_empty()
        });

        self.custom_subs.retain(|_, funcs| {
            funcs.retain(|f| f != func_id);
            !funcs.is_empty()
        });
    }
}
