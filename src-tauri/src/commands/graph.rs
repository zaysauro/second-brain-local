use crate::database::{Database, GraphEdge, GraphNode, GraphSnapshot};
use tauri::State;

#[tauri::command]
pub fn get_graph_snapshot(database: State<'_, Database>) -> Result<GraphSnapshot, String> {
    database.graph_snapshot().map_err(|e| format!("Falha ao carregar o grafo local: {e}"))
}

#[tauri::command]
pub fn create_graph_node(database: State<'_, Database>, title: String, kind: String, content: String) -> Result<GraphNode, String> {
    if title.trim().is_empty() { return Err("O título do nó não pode ficar vazio.".into()); }
    if title.chars().count() > 120 { return Err("O título deve ter no máximo 120 caracteres.".into()); }
    let allowed = ["note", "project", "person", "concept", "source"];
    if !allowed.contains(&kind.as_str()) { return Err("Tipo de nó inválido.".into()); }
    database.create_graph_node(title.trim(), &kind, &content).map_err(|e| format!("Falha ao criar nó: {e}"))
}

#[tauri::command]
pub fn connect_graph_nodes(database: State<'_, Database>, source_id: String, target_id: String, relation: String) -> Result<(), String> {
    if source_id == target_id { return Err("Escolha dois nós diferentes.".into()); }
    if relation.trim().is_empty() || relation.chars().count() > 80 { return Err("A relação deve ter entre 1 e 80 caracteres.".into()); }
    database.connect_graph_nodes(&source_id, &target_id, relation.trim()).map_err(|e| format!("Falha ao criar conexão: {e}"))
}
