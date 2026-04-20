#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, Vec, String};

#[contracttype]
#[derive(Clone)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub completed: bool,
}

#[contract]
pub struct TodoContract;

#[contractimpl]
impl TodoContract {

    // ambil semua task
    pub fn get_tasks(env: Env) -> Vec<Task> {
        let key = Symbol::short("TASKS");
        env.storage().instance().get(&key).unwrap_or(Vec::new(&env))
    }

    // tambah task
    pub fn add_task(env: Env, title: String) {
        let key = Symbol::short("TASKS");
        let mut tasks: Vec<Task> = env.storage().instance().get(&key).unwrap_or(Vec::new(&env));

        let id = tasks.len() as u64 + 1;

        let task = Task {
            id,
            title,
            completed: false,
        };

        tasks.push_back(task);
        env.storage().instance().set(&key, &tasks);
    }

    // tandai selesai
    pub fn complete_task(env: Env, id: u64) {
        let key = Symbol::short("TASKS");
        let mut tasks: Vec<Task> = env.storage().instance().get(&key).unwrap();

        for i in 0..tasks.len() {
            let mut t = tasks.get(i).unwrap();
            if t.id == id {
                t.completed = true;
                tasks.set(i, t);
            }
        }

        env.storage().instance().set(&key, &tasks);
    }

    // hapus task
    pub fn delete_task(env: Env, id: u64) {
        let key = Symbol::short("TASKS");
        let mut tasks: Vec<Task> = env.storage().instance().get(&key).unwrap();

        let mut new_tasks = Vec::new(&env);

        for i in 0..tasks.len() {
            let t = tasks.get(i).unwrap();
            if t.id != id {
                new_tasks.push_back(t);
            }
        }

        env.storage().instance().set(&key, &new_tasks);
    }
}