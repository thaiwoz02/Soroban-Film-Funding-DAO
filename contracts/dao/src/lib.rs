//! DAO Governance Contract
//!
//! Manages proposals, voting, and member governance for the Film Funding DAO.

#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, vec, Address, Env, Map, String, Symbol, Vec,
};

// ── Storage Keys ──────────────────────────────────────────────────────────────

const PROPOSALS: Symbol = symbol_short!("PROPOSALS");
const MEMBERS: Symbol = symbol_short!("MEMBERS");
const NEXT_ID: Symbol = symbol_short!("NEXT_ID");

// ── Data Types ────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone)]
pub enum ProposalStatus {
    Active,
    Passed,
    Rejected,
    Executed,
}

#[contracttype]
#[derive(Clone)]
pub struct Proposal {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub proposer: Address,
    pub votes_for: u64,
    pub votes_against: u64,
    pub status: ProposalStatus,
    pub end_ledger: u32,
}

// ── Contract ──────────────────────────────────────────────────────────────────

#[contract]
pub struct DaoContract;

#[contractimpl]
impl DaoContract {
    /// Register a new DAO member.
    pub fn register_member(env: Env, member: Address) {
        member.require_auth();
        let mut members: Vec<Address> = env
            .storage()
            .persistent()
            .get(&MEMBERS)
            .unwrap_or(vec![&env]);
        if !members.contains(&member) {
            members.push_back(member);
            env.storage().persistent().set(&MEMBERS, &members);
        }
    }

    /// Submit a new governance proposal.
    pub fn submit_proposal(
        env: Env,
        proposer: Address,
        title: String,
        description: String,
        voting_period_ledgers: u32,
    ) -> u64 {
        proposer.require_auth();

        let id: u64 = env
            .storage()
            .persistent()
            .get(&NEXT_ID)
            .unwrap_or(0u64);

        let proposal = Proposal {
            id,
            title,
            description,
            proposer,
            votes_for: 0,
            votes_against: 0,
            status: ProposalStatus::Active,
            end_ledger: env.ledger().sequence() + voting_period_ledgers,
        };

        let mut proposals: Map<u64, Proposal> = env
            .storage()
            .persistent()
            .get(&PROPOSALS)
            .unwrap_or(Map::new(&env));

        proposals.set(id, proposal);
        env.storage().persistent().set(&PROPOSALS, &proposals);
        env.storage().persistent().set(&NEXT_ID, &(id + 1));

        id
    }

    /// Cast a vote on an active proposal.
    pub fn vote(env: Env, voter: Address, proposal_id: u64, support: bool) {
        voter.require_auth();

        let mut proposals: Map<u64, Proposal> = env
            .storage()
            .persistent()
            .get(&PROPOSALS)
            .unwrap_or(Map::new(&env));

        let mut proposal = proposals.get(proposal_id).expect("Proposal not found");

        assert!(
            env.ledger().sequence() <= proposal.end_ledger,
            "Voting period has ended"
        );

        if support {
            proposal.votes_for += 1;
        } else {
            proposal.votes_against += 1;
        }

        proposals.set(proposal_id, proposal);
        env.storage().persistent().set(&PROPOSALS, &proposals);
    }

    /// Finalize a proposal after its voting period ends.
    pub fn finalize_proposal(env: Env, proposal_id: u64) {
        let mut proposals: Map<u64, Proposal> = env
            .storage()
            .persistent()
            .get(&PROPOSALS)
            .unwrap_or(Map::new(&env));

        let mut proposal = proposals.get(proposal_id).expect("Proposal not found");

        assert!(
            env.ledger().sequence() > proposal.end_ledger,
            "Voting period still active"
        );

        proposal.status = if proposal.votes_for > proposal.votes_against {
            ProposalStatus::Passed
        } else {
            ProposalStatus::Rejected
        };

        proposals.set(proposal_id, proposal);
        env.storage().persistent().set(&PROPOSALS, &proposals);
    }

    /// Get a proposal by ID.
    pub fn get_proposal(env: Env, proposal_id: u64) -> Proposal {
        let proposals: Map<u64, Proposal> = env
            .storage()
            .persistent()
            .get(&PROPOSALS)
            .unwrap_or(Map::new(&env));
        proposals.get(proposal_id).expect("Proposal not found")
    }

    /// Get all registered members.
    pub fn get_members(env: Env) -> Vec<Address> {
        env.storage()
            .persistent()
            .get(&MEMBERS)
            .unwrap_or(vec![&env])
    }
}
