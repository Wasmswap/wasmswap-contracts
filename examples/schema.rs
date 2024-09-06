use std::fs::create_dir_all;

use cosmwasm_schema::{remove_schemas, write_api};

use wasmswap::msg::{
    ExecuteMsg, InstantiateMsg, MigrateMsg, QueryMsg
    ,
};

fn main() {
    write_api! {
        instantiate: InstantiateMsg,
        execute: ExecuteMsg,
        query: QueryMsg,
        migrate: MigrateMsg
    }
}
