//! Film Funding & Escrow Contract
//!
//! Handles token-based crowdfunding with milestone-based fund release.

#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, token, vec, Address, Env, Map, String,
    Symbol, Vec,
};

// ── Storage Keys ──────────────────────────────────────────────────────────────

const PROJECTS: Symbol = symbol_short!("PROJECTS");
const NEXT_ID: Symbol = symbol_short!("NEXT_ID");

// ── Data Types ────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone)]
pub enum ProjectStatus {
    Active,
    Funded,
    Cancelled,
    Completed,
}

#[contracttype]
#[derive(Clone)]
pub struct Milestone {
    pub description: String,
    pub amount: i128,
    pub released: bool,
}

#[contracttype]
#[derive(Clone)]
pub struct Project {
    pub id: u64,
    pub creator: Address,
    pub title: String,
    pub goal: i128,
    pub raised: i128,
    pub token: Address,
    pub deadline_ledger: u32,
    pub status: ProjectStatus,
    pub milestones: Vec<Milestone>,
}

// ── Contract ──────────────────────────────────────────────────────────────────

#[contract]
pub struct FundingContract;

#[contractimpl]
impl FundingContract {
    /// Create a new film funding project.
    pub fn create_project(
        env: Env,
        creator: Address,
        title: String,
        goal: i128,
        token: Address,
        deadline_ledger: u32,
        milestones: Vec<Milestone>,
    ) -> u64 {
        creator.require_auth();

        let id: u64 = env
            .storage()
            .persistent()
            .get(&NEXT_ID)
            .unwrap_or(0u64);

        let project = Project {
            id,
            creator,
            title,
            goal,
            raised: 0,
            token,
            deadline_ledger,
            status: ProjectStatus::Active,
            milestones,
        };

        let mut projects: Map<u64, Project> = env
            .storage()
            .persistent()
            .get(&PROJECTS)
            .unwrap_or(Map::new(&env));

        projects.set(id, project);
        env.storage().persistent().set(&PROJECTS, &projects);
        env.storage().persistent().set(&NEXT_ID, &(id + 1));

        id
    }

    /// Contribute tokens to a project.
    pub fn contribute(env: Env, contributor: Address, project_id: u64, amount: i128) {
        contributor.require_auth();

        let mut projects: Map<u64, Project> = env
            .storage()
            .persistent()
            .get(&PROJECTS)
            .unwrap_or(Map::new(&env));

        let mut project = projects.get(project_id).expect("Project not found");

        assert!(
            env.ledger().sequence() <= project.deadline_ledger,
            "Funding deadline passed"
        );
        assert!(amount > 0, "Amount must be positive");

        // Transfer tokens from contributor to this contract (escrow)
        let token_client = token::Client::new(&env, &project.token);
        token_client.transfer(&contributor, &env.current_contract_address(), &amount);

        project.raised += amount;

        if project.raised >= project.goal {
            project.status = ProjectStatus::Funded;
        }

        projects.set(project_id, project);
        env.storage().persistent().set(&PROJECTS, &projects);
    }

    /// Release funds for a specific milestone (DAO-approved).
    pub fn release_milestone(env: Env, approver: Address, project_id: u64, milestone_index: u32) {
        approver.require_auth();

        let mut projects: Map<u64, Project> = env
            .storage()
            .persistent()
            .get(&PROJECTS)
            .unwrap_or(Map::new(&env));

        let mut project = projects.get(project_id).expect("Project not found");

        let mut milestones = project.milestones.clone();
        let mut milestone = milestones.get(milestone_index).expect("Milestone not found");

        assert!(!milestone.released, "Milestone already released");

        let token_client = token::Client::new(&env, &project.token);
        token_client.transfer(
            &env.current_contract_address(),
            &project.creator,
            &milestone.amount,
        );

        milestone.released = true;
        milestones.set(milestone_index, milestone);
        project.milestones = milestones;

        projects.set(project_id, project);
        env.storage().persistent().set(&PROJECTS, &projects);
    }

    /// Cancel a project and allow refunds (if goal not met after deadline).
    pub fn cancel_project(env: Env, project_id: u64) {
        let mut projects: Map<u64, Project> = env
            .storage()
            .persistent()
            .get(&PROJECTS)
            .unwrap_or(Map::new(&env));

        let mut project = projects.get(project_id).expect("Project not found");

        assert!(
            env.ledger().sequence() > project.deadline_ledger,
            "Deadline not yet passed"
        );
        assert!(project.raised < project.goal, "Goal was met, cannot cancel");

        project.status = ProjectStatus::Cancelled;
        projects.set(project_id, project);
        env.storage().persistent().set(&PROJECTS, &projects);
    }

    /// Get project details.
    pub fn get_project(env: Env, project_id: u64) -> Project {
        let projects: Map<u64, Project> = env
            .storage()
            .persistent()
            .get(&PROJECTS)
            .unwrap_or(Map::new(&env));
        projects.get(project_id).expect("Project not found")
    }
}
