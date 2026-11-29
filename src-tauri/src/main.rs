#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod commands;
mod database;
use database::Database;
fn main(){
 let database=Database::initialize().expect("Não foi possível inicializar o banco local do SBL");
 tauri::Builder::default().manage(database)
 .invoke_handler(tauri::generate_handler![
  commands::system::get_dashboard_stats,
  commands::graph::get_graph_snapshot,
  commands::graph::create_graph_node,
  commands::graph::connect_graph_nodes
 ])
 .run(tauri::generate_context!()).expect("Erro ao executar o Second Brain Local");
}
