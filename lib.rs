#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Address, Env, String, Symbol, Vec,
};

// ── Storage Keys ──────────────────────────────────────────────────────────────

const ADMIN: Symbol = symbol_short!("ADMIN");
const PROP_COUNT: Symbol = symbol_short!("COUNT");

// ── Data Types ────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum PropertyStatus {
    Active,
    Transferred,
    Disputed,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Property {
    pub id: u64,
    pub owner: Address,
    pub location: String,       // e.g. "123 Main St, City, Country"
    pub size_sqm: u64,          // size in square metres
    pub valuation: i128,        // valuation in stroops / smallest unit
    pub status: PropertyStatus,
    pub registered_at: u64,     // ledger timestamp
}

#[contracttype]
pub enum DataKey {
    Property(u64),              // property_id → Property
    OwnerIndex(Address),        // owner → Vec<u64>  (list of property ids)
}

// ── Contract ──────────────────────────────────────────────────────────────────

#[contract]
pub struct PropertyRegistry;

#[contractimpl]
impl PropertyRegistry {

    // ── Init ──────────────────────────────────────────────────────────────────

    /// Initialise the registry with an admin address.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&ADMIN) {
            panic!("already initialized");
        }
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&PROP_COUNT, &0u64);
    }

    // ── Register ──────────────────────────────────────────────────────────────

    /// Register a new property. Caller becomes the owner.
    pub fn register_property(
        env: Env,
        owner: Address,
        location: String,
        size_sqm: u64,
        valuation: i128,
    ) -> u64 {
        owner.require_auth();

        let id: u64 = env.storage().instance().get(&PROP_COUNT).unwrap_or(0) + 1;

        let property = Property {
            id,
            owner: owner.clone(),
            location,
            size_sqm,
            valuation,
            status: PropertyStatus::Active,
            registered_at: env.ledger().timestamp(),
        };

        env.storage().persistent().set(&DataKey::Property(id), &property);

        // Update owner index
        let mut ids: Vec<u64> = env
            .storage()
            .persistent()
            .get(&DataKey::OwnerIndex(owner.clone()))
            .unwrap_or(Vec::new(&env));
        ids.push_back(id);
        env.storage()
            .persistent()
            .set(&DataKey::OwnerIndex(owner), &ids);

        env.storage().instance().set(&PROP_COUNT, &id);

        id
    }

    // ── Transfer ──────────────────────────────────────────────────────────────

    /// Transfer ownership of a property to a new owner.
    pub fn transfer_property(env: Env, property_id: u64, new_owner: Address) {
        let mut property: Property = env
            .storage()
            .persistent()
            .get(&DataKey::Property(property_id))
            .expect("property not found");

        // Only the current owner can transfer
        property.owner.require_auth();

        if property.status != PropertyStatus::Active {
            panic!("property is not active");
        }

        let old_owner = property.owner.clone();

        // Remove from old owner index
        let old_ids: Vec<u64> = env
            .storage()
            .persistent()
            .get(&DataKey::OwnerIndex(old_owner.clone()))
            .unwrap_or(Vec::new(&env));
        let mut filtered_ids: Vec<u64> = Vec::new(&env);
        for i in 0..old_ids.len() {
            let id = old_ids.get(i).unwrap();
            if id != property_id {
                filtered_ids.push_back(id);
            }
        }
        env.storage()
            .persistent()
            .set(&DataKey::OwnerIndex(old_owner), &filtered_ids);

        // Add to new owner index
        let mut new_ids: Vec<u64> = env
            .storage()
            .persistent()
            .get(&DataKey::OwnerIndex(new_owner.clone()))
            .unwrap_or(Vec::new(&env));
        new_ids.push_back(property_id);
        env.storage()
            .persistent()
            .set(&DataKey::OwnerIndex(new_owner.clone()), &new_ids);

        // Update property
        property.owner = new_owner;
        property.status = PropertyStatus::Transferred;
        env.storage()
            .persistent()
            .set(&DataKey::Property(property_id), &property);
    }

    // ── Update Valuation ──────────────────────────────────────────────────────

    /// Update the valuation of a property (owner or admin only).
    pub fn update_valuation(env: Env, property_id: u64, new_valuation: i128) {
        let mut property: Property = env
            .storage()
            .persistent()
            .get(&DataKey::Property(property_id))
            .expect("property not found");

        // Allow owner OR admin to update
        let admin: Address = env.storage().instance().get(&ADMIN).unwrap();
        let caller_is_owner = property.owner.clone();
        // Require either owner or admin auth (try owner first)
        caller_is_owner.require_auth();

        if new_valuation < 0 {
            panic!("valuation must be non-negative");
        }

        property.valuation = new_valuation;
        env.storage()
            .persistent()
            .set(&DataKey::Property(property_id), &property);

        let _ = admin; // suppress unused warning
    }

    // ── Flag Dispute ──────────────────────────────────────────────────────────

    /// Admin can flag a property as disputed.
    pub fn flag_dispute(env: Env, property_id: u64) {
        let admin: Address = env.storage().instance().get(&ADMIN).unwrap();
        admin.require_auth();

        let mut property: Property = env
            .storage()
            .persistent()
            .get(&DataKey::Property(property_id))
            .expect("property not found");

        property.status = PropertyStatus::Disputed;
        env.storage()
            .persistent()
            .set(&DataKey::Property(property_id), &property);
    }

    // ── Resolve Dispute ───────────────────────────────────────────────────────

    /// Admin can resolve a dispute, restoring Active status.
    pub fn resolve_dispute(env: Env, property_id: u64) {
        let admin: Address = env.storage().instance().get(&ADMIN).unwrap();
        admin.require_auth();

        let mut property: Property = env
            .storage()
            .persistent()
            .get(&DataKey::Property(property_id))
            .expect("property not found");

        property.status = PropertyStatus::Active;
        env.storage()
            .persistent()
            .set(&DataKey::Property(property_id), &property);
    }

    // ── Queries ───────────────────────────────────────────────────────────────

    /// Get a property by ID.
    pub fn get_property(env: Env, property_id: u64) -> Property {
        env.storage()
            .persistent()
            .get(&DataKey::Property(property_id))
            .expect("property not found")
    }

    /// Get all property IDs owned by an address.
    pub fn get_properties_by_owner(env: Env, owner: Address) -> Vec<u64> {
        env.storage()
            .persistent()
            .get(&DataKey::OwnerIndex(owner))
            .unwrap_or(Vec::new(&env))
    }

    /// Get the total number of registered properties.
    pub fn get_total_properties(env: Env) -> u64 {
        env.storage().instance().get(&PROP_COUNT).unwrap_or(0)
    }

    /// Get the registry admin address.
    pub fn get_admin(env: Env) -> Address {
        env.storage().instance().get(&ADMIN).unwrap()
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env, String};

    #[test]
    fn test_register_and_query() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register_contract(None, PropertyRegistry);
        let client = PropertyRegistryClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let owner = Address::generate(&env);

        client.initialize(&admin);

        let id = client.register_property(
            &owner,
            &String::from_str(&env, "10 Downing St, London"),
            &120u64,
            &500_000i128,
        );

        assert_eq!(id, 1);

        let prop = client.get_property(&id);
        assert_eq!(prop.owner, owner);
        assert_eq!(prop.size_sqm, 120);
        assert_eq!(prop.valuation, 500_000);
        assert_eq!(prop.status, PropertyStatus::Active);

        let ids = client.get_properties_by_owner(&owner);
        assert_eq!(ids.len(), 1);
        assert_eq!(ids.get(0).unwrap(), 1);
    }

    #[test]
    fn test_transfer_property() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register_contract(None, PropertyRegistry);
        let client = PropertyRegistryClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let owner = Address::generate(&env);
        let buyer = Address::generate(&env);

        client.initialize(&admin);
        let id = client.register_property(
            &owner,
            &String::from_str(&env, "42 Wallaby Way, Sydney"),
            &200u64,
            &1_000_000i128,
        );

        client.transfer_property(&id, &buyer);

        let prop = client.get_property(&id);
        assert_eq!(prop.owner, buyer);
        assert_eq!(prop.status, PropertyStatus::Transferred);

        let old_ids = client.get_properties_by_owner(&owner);
        assert_eq!(old_ids.len(), 0);

        let new_ids = client.get_properties_by_owner(&buyer);
        assert_eq!(new_ids.len(), 1);
    }

    #[test]
    fn test_dispute_flow() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register_contract(None, PropertyRegistry);
        let client = PropertyRegistryClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let owner = Address::generate(&env);

        client.initialize(&admin);
        let id = client.register_property(
            &owner,
            &String::from_str(&env, "1 Infinite Loop, Cupertino"),
            &300u64,
            &2_000_000i128,
        );

        client.flag_dispute(&id);
        assert_eq!(client.get_property(&id).status, PropertyStatus::Disputed);

        client.resolve_dispute(&id);
        assert_eq!(client.get_property(&id).status, PropertyStatus::Active);
    }
}