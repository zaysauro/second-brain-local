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
  commands::graph::connect_graph_nodes,
  commands::library::add_library_folder,
  commands::library::list_library_folders,
  commands::library::index_library,
  commands::ai::ollama_status,
  commands::ai::ask_local_brain,
  commands::ai::list_chat_history,
  commands::ai::embed_pending_documents,
  commands::notes::list_notes,
  commands::notes::save_note,
  commands::notes::delete_note,
  commands::memories::list_memories,
  commands::memories::create_memory,
  commands::memories::update_memory
 ])
 .run(tauri::generate_context!()).expect("Erro ao executar o Second Brain Local");
}
