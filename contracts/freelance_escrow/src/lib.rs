#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map, String};

#[contract]
pub struct FreelanceEscrow;

#[contractimpl]
impl FreelanceEscrow {
    /// Initialize the contract
    pub fn init(env: Env) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
    }

    /// Helper to create a String from &str
    fn str_to_string(env: &Env, s: &str) -> String {
        String::from_str(env, s)
    }

    /// Client creates a milestone: locks funds
    pub fn create_milestone(env: Env, client: Address, milestone_id: u64, freelancer: Address, amount: u64) {
        client.require_auth();

        let mut milestones: Map<u64, (Address, Address, u64, String)> = env
            .storage()
            .instance()
            .get(&"milestones")
            .unwrap_or(Map::new(&env));

        if milestones.contains_key(milestone_id) {
            panic!("Milestone already exists");
        }

        let status = Self::str_to_string(&env, "active");
        milestones.set(milestone_id, (client.clone(), freelancer, amount, status));
        env.storage().instance().set(&"milestones", &milestones);
    }

    /// Client approves and releases funds to freelancer
    pub fn approve_milestone(env: Env, client: Address, milestone_id: u64) {
        client.require_auth();

        let mut milestones: Map<u64, (Address, Address, u64, String)> = env
            .storage()
            .instance()
            .get(&"milestones")
            .unwrap_or(Map::new(&env));

        let entry = milestones.get(milestone_id).unwrap_or_else(|| {
            panic!("Milestone not found");
        });

        let (stored_client, freelancer, amount, status) = entry;

        if client != stored_client {
            panic!("Only client can approve");
        }

        let current_status = status;
        if current_status != Self::str_to_string(&env, "active") {
            panic!("Milestone not active");
        }

        let approved_status = Self::str_to_string(&env, "approved");
        milestones.set(milestone_id, (stored_client, freelancer, amount, approved_status));
        env.storage().instance().set(&"milestones", &milestones);
    }

    /// Client disputes a milestone
    pub fn dispute_milestone(env: Env, client: Address, milestone_id: u64) {
        client.require_auth();

        let mut milestones: Map<u64, (Address, Address, u64, String)> = env
            .storage()
            .instance()
            .get(&"milestones")
            .unwrap_or(Map::new(&env));

        let entry = milestones.get(milestone_id).unwrap_or_else(|| {
            panic!("Milestone not found");
        });

        let (stored_client, freelancer, amount, status) = entry;

        if client != stored_client {
            panic!("Only client can dispute");
        }

        let current_status = status;
        if current_status != Self::str_to_string(&env, "active") {
            panic!("Milestone not active");
        }

        let disputed_status = Self::str_to_string(&env, "disputed");
        milestones.set(milestone_id, (stored_client, freelancer, amount, disputed_status));
        env.storage().instance().set(&"milestones", &milestones);
    }

    /// Admin resolves dispute: if client_wins, refund client; else release to freelancer
    pub fn resolve_dispute(env: Env, admin: Address, milestone_id: u64, client_wins: bool) {
        admin.require_auth();

        let mut milestones: Map<u64, (Address, Address, u64, String)> = env
            .storage()
            .instance()
            .get(&"milestones")
            .unwrap_or(Map::new(&env));

        let entry = milestones.get(milestone_id).unwrap_or_else(|| {
            panic!("Milestone not found");
        });

        let (stored_client, freelancer, amount, status) = entry;

        let current_status = status;
        if current_status != Self::str_to_string(&env, "disputed") {
            panic!("Milestone not disputed");
        }

        let resolved_status = Self::str_to_string(&env, "resolved");
        if client_wins {
            milestones.set(milestone_id, (stored_client, freelancer, amount, resolved_status));
        } else {
            milestones.set(milestone_id, (stored_client, freelancer, amount, resolved_status));
        }
        env.storage().instance().set(&"milestones", &milestones);
    }

    /// Get milestone details
    pub fn get_milestone(env: Env, milestone_id: u64) -> Option<(Address, Address, u64, String)> {
        let milestones: Map<u64, (Address, Address, u64, String)> = env
            .storage()
            .instance()
            .get(&"milestones")
            .unwrap_or(Map::new(&env));
        milestones.get(milestone_id)
    }
}
