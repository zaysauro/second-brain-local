use crate::database::{Database,GraphNode};
use tauri::State;
#[tauri::command]
pub fn list_notes(database:State<'_,Database>)->Result<Vec<GraphNode>,String>{database.list_notes().map_err(|e|e.to_string())}
#[tauri::command]
pub fn save_note(database:State<'_,Database>,id:Option<String>,title:String,content:String)->Result<GraphNode,String>{
 let title=title.trim();if title.is_empty(){return Err("O título da nota é obrigatório.".into())}
 if title.chars().count()>160{return Err("O título deve ter até 160 caracteres.".into())}
 if content.chars().count()>100_000{return Err("A nota excede o limite de 100 mil caracteres.".into())}
 if let Some(ref note_id)=id {if note_id.starts_with("document-"){return Err("Documentos importados são somente leitura nesta versão.".into())}}
 database.save_note(id.as_deref(),title,&content).map_err(|e|e.to_string())
}
#[tauri::command]
pub fn delete_note(database:State<'_,Database>,id:String)->Result<bool,String>{
 if id.starts_with("document-"){return Err("Documentos importados não podem ser apagados pelo editor.".into())}
 database.delete_note(&id).map(|n|n>0).map_err(|e|e.to_string())
}
