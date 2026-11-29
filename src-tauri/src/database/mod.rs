use directories::ProjectDirs;
use rusqlite::{params, Connection, OptionalExtension, Result};
use serde::Serialize;
use sha2::{Digest,Sha256};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Database { connection: Mutex<Connection> }

#[derive(Serialize, Clone)]
pub struct GraphNode { pub id:String, pub title:String, pub kind:String, pub content:String, pub created_at:String }
#[derive(Serialize, Clone)]
pub struct GraphEdge { pub id:String, pub source_id:String, pub target_id:String, pub relation:String }
#[derive(Serialize, Clone)]
pub struct ChatMessage { pub id:String, pub conversation_id:String, pub role:String, pub content:String, pub created_at:String }
#[derive(Serialize, Clone)]
pub struct Memory { pub id:String, pub category:String, pub content:String, pub confidence:f64, pub source_refs:String, pub status:String, pub created_at:String }
#[derive(Serialize)]
pub struct GraphSnapshot { pub nodes:Vec<GraphNode>, pub edges:Vec<GraphEdge> }

impl Database {
 pub fn initialize()->Result<Self>{
  let path=database_path();
  if let Some(parent)=path.parent(){std::fs::create_dir_all(parent).map_err(|e|rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;}
  let connection=Connection::open(path)?;
  connection.pragma_update(None,"journal_mode","WAL")?;
  connection.pragma_update(None,"foreign_keys","ON")?;
  connection.busy_timeout(std::time::Duration::from_secs(5))?;
  connection.execute_batch("CREATE TABLE IF NOT EXISTS schema_migrations(version INTEGER PRIMARY KEY,applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
  CREATE TABLE IF NOT EXISTS documents(id TEXT PRIMARY KEY,file_path TEXT NOT NULL UNIQUE,file_name TEXT NOT NULL,file_type TEXT NOT NULL,content_hash TEXT,status TEXT NOT NULL DEFAULT 'pending' CHECK(status IN ('pending','processing','indexed','error','excluded')),file_size INTEGER NOT NULL DEFAULT 0,created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,indexed_at TEXT,error_message TEXT);
  CREATE INDEX IF NOT EXISTS idx_documents_status ON documents(status); CREATE INDEX IF NOT EXISTS idx_documents_hash ON documents(content_hash);
  CREATE TABLE IF NOT EXISTS memories(id TEXT PRIMARY KEY,category TEXT NOT NULL,content TEXT NOT NULL,confidence REAL NOT NULL DEFAULT 0.0 CHECK(confidence>=0.0 AND confidence<=1.0),source_refs TEXT NOT NULL DEFAULT '[]',status TEXT NOT NULL DEFAULT 'candidate' CHECK(status IN ('candidate','confirmed','rejected','archived')),created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
  CREATE INDEX IF NOT EXISTS idx_memories_category ON memories(category); CREATE INDEX IF NOT EXISTS idx_memories_status ON memories(status);
  CREATE TABLE IF NOT EXISTS graph_nodes(id TEXT PRIMARY KEY,title TEXT NOT NULL,kind TEXT NOT NULL CHECK(kind IN ('note','project','person','concept','source')),content TEXT NOT NULL DEFAULT '',created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
  CREATE INDEX IF NOT EXISTS idx_graph_nodes_kind ON graph_nodes(kind);
  CREATE TABLE IF NOT EXISTS graph_edges(id TEXT PRIMARY KEY,source_id TEXT NOT NULL REFERENCES graph_nodes(id) ON DELETE CASCADE,target_id TEXT NOT NULL REFERENCES graph_nodes(id) ON DELETE CASCADE,relation TEXT NOT NULL,created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,CHECK(source_id <> target_id),UNIQUE(source_id,target_id,relation));
  CREATE INDEX IF NOT EXISTS idx_graph_edges_source ON graph_edges(source_id); CREATE INDEX IF NOT EXISTS idx_graph_edges_target ON graph_edges(target_id);
  CREATE TABLE IF NOT EXISTS document_content(document_id TEXT PRIMARY KEY REFERENCES documents(id) ON DELETE CASCADE,content TEXT NOT NULL,updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
  CREATE TABLE IF NOT EXISTS document_embeddings(document_id TEXT PRIMARY KEY REFERENCES documents(id) ON DELETE CASCADE,model TEXT NOT NULL,vector_json TEXT NOT NULL,updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
  CREATE VIRTUAL TABLE IF NOT EXISTS document_fts USING fts5(document_id UNINDEXED,file_name,content, tokenize=unicode61);
  CREATE TABLE IF NOT EXISTS watched_folders(path TEXT PRIMARY KEY,recursive INTEGER NOT NULL DEFAULT 1,enabled INTEGER NOT NULL DEFAULT 1,created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
  CREATE TABLE IF NOT EXISTS chat_messages(id TEXT PRIMARY KEY,conversation_id TEXT NOT NULL,role TEXT NOT NULL CHECK(role IN ('user','assistant')),content TEXT NOT NULL,created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
  CREATE INDEX IF NOT EXISTS idx_chat_messages_conversation ON chat_messages(conversation_id,created_at);
  INSERT OR IGNORE INTO schema_migrations(version) VALUES(1); INSERT OR IGNORE INTO schema_migrations(version) VALUES(2); INSERT OR IGNORE INTO schema_migrations(version) VALUES(3); INSERT OR IGNORE INTO schema_migrations(version) VALUES(4);")?;
  Ok(Self{connection:Mutex::new(connection)})
 }
 pub fn chat_history(&self,conversation_id:&str,limit:i64)->Result<Vec<ChatMessage>>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  let mut q=c.prepare("SELECT id,conversation_id,role,content,created_at FROM (SELECT rowid,* FROM chat_messages WHERE conversation_id=?1 ORDER BY rowid DESC LIMIT ?2) ORDER BY rowid ASC")?;
  let rows=q.query_map(params![conversation_id,limit],|r|Ok(ChatMessage{id:r.get(0)?,conversation_id:r.get(1)?,role:r.get(2)?,content:r.get(3)?,created_at:r.get(4)?}))?;
  rows.collect()
 }
 pub fn save_chat_message(&self,conversation_id:&str,role:&str,content:&str)->Result<()>{
  let id=format!("chat-{}",SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos());
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  c.execute("INSERT INTO chat_messages(id,conversation_id,role,content) VALUES(?1,?2,?3,?4)",params![id,conversation_id,role,content])?;Ok(())
 }
 pub fn list_memories(&self)->Result<Vec<Memory>>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  let mut q=c.prepare("SELECT id,category,content,confidence,source_refs,status,created_at FROM memories ORDER BY updated_at DESC")?;
  let rows=q.query_map([],|r|Ok(Memory{id:r.get(0)?,category:r.get(1)?,content:r.get(2)?,confidence:r.get(3)?,source_refs:r.get(4)?,status:r.get(5)?,created_at:r.get(6)?}))?;
  rows.collect()
 }
 pub fn create_memory(&self,category:&str,content:&str,confidence:f64,source_refs:&str)->Result<Memory>{
  let id=format!("memory-{}",SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos());
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  c.execute("INSERT INTO memories(id,category,content,confidence,source_refs,status) VALUES(?1,?2,?3,?4,?5,'candidate')",params![id,category,content,confidence,source_refs])?;
  c.query_row("SELECT id,category,content,confidence,source_refs,status,created_at FROM memories WHERE id=?1",params![id],|r|Ok(Memory{id:r.get(0)?,category:r.get(1)?,content:r.get(2)?,confidence:r.get(3)?,source_refs:r.get(4)?,status:r.get(5)?,created_at:r.get(6)?}))
 }
 pub fn update_memory(&self,id:&str,category:&str,content:&str,confidence:f64,source_refs:&str,status:&str)->Result<usize>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  c.execute("UPDATE memories SET category=?2,content=?3,confidence=?4,source_refs=?5,status=?6,updated_at=CURRENT_TIMESTAMP WHERE id=?1",params![id,category,content,confidence,source_refs,status])
 }
 pub fn count_records(&self)->Result<(i64,i64)>{let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;let d=c.query_row("SELECT COUNT(*) FROM documents WHERE status='indexed'",[],|r|r.get(0))?;let m=c.query_row("SELECT COUNT(*) FROM memories WHERE status='confirmed'",[],|r|r.get(0))?;Ok((d,m))}
 pub fn graph_snapshot(&self)->Result<GraphSnapshot>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  let mut ns=c.prepare("SELECT id,title,kind,content,created_at FROM graph_nodes ORDER BY created_at DESC")?;
  let nodes=ns.query_map([],|r|Ok(GraphNode{id:r.get(0)?,title:r.get(1)?,kind:r.get(2)?,content:r.get(3)?,created_at:r.get(4)?}))?.collect::<Result<Vec<_>>>()?;
  let mut es=c.prepare("SELECT id,source_id,target_id,relation FROM graph_edges ORDER BY created_at DESC")?;
  let edges=es.query_map([],|r|Ok(GraphEdge{id:r.get(0)?,source_id:r.get(1)?,target_id:r.get(2)?,relation:r.get(3)?}))?.collect::<Result<Vec<_>>>()?;
  Ok(GraphSnapshot{nodes,edges})
 }
 pub fn create_graph_node(&self,title:&str,kind:&str,content:&str)->Result<GraphNode>{
  let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
  let id=format!("node-{now}");
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  c.execute("INSERT INTO graph_nodes(id,title,kind,content) VALUES(?1,?2,?3,?4)",params![id,title,kind,content])?;
  c.query_row("SELECT id,title,kind,content,created_at FROM graph_nodes WHERE id=?1",params![id],|r|Ok(GraphNode{id:r.get(0)?,title:r.get(1)?,kind:r.get(2)?,content:r.get(3)?,created_at:r.get(4)?}))
 }
 pub fn connect_graph_nodes(&self,source:&str,target:&str,relation:&str)->Result<()>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  let count:i64=c.query_row("SELECT COUNT(*) FROM graph_nodes WHERE id IN (?1,?2)",params![source,target],|r|r.get(0))?;
  if count!=2{return Err(rusqlite::Error::QueryReturnedNoRows)}
  let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
  c.execute("INSERT OR IGNORE INTO graph_edges(id,source_id,target_id,relation) VALUES(?1,?2,?3,?4)",params![format!("edge-{now}"),source,target,relation])?;
  Ok(())
 }
 pub fn list_notes(&self)->Result<Vec<GraphNode>>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  let mut q=c.prepare("SELECT id,title,kind,content,created_at FROM graph_nodes WHERE kind='note' ORDER BY updated_at DESC")?;
  let rows=q.query_map([],|r|Ok(GraphNode{id:r.get(0)?,title:r.get(1)?,kind:r.get(2)?,content:r.get(3)?,created_at:r.get(4)?}))?;
  rows.collect()
 }
 pub fn save_note(&self,id:Option<&str>,title:&str,content:&str)->Result<GraphNode>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  let note_id=id.map(str::to_owned).unwrap_or_else(||format!("note-{}",SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos()));
  if id.is_some(){let kind:Option<String>=c.query_row("SELECT kind FROM graph_nodes WHERE id=?1",params![note_id],|r|r.get(0)).optional()?;if kind.as_deref()!=Some("note"){return Err(rusqlite::Error::QueryReturnedNoRows)}}
  c.execute("INSERT INTO graph_nodes(id,title,kind,content) VALUES(?1,?2,'note',?3) ON CONFLICT(id) DO UPDATE SET title=excluded.title,content=excluded.content,updated_at=CURRENT_TIMESTAMP",params![note_id,title,content])?;
  c.execute("DELETE FROM graph_edges WHERE source_id=?1 AND relation='wikilink'",params![note_id])?;
  let mut rest=content;let mut links=Vec::new();
  while let Some(start)=rest.find("[["){rest=&rest[start+2..];if let Some(end)=rest.find("]]"){let target=rest[..end].split('|').next().unwrap_or("").trim().to_lowercase();if !target.is_empty(){links.push(target)}rest=&rest[end+2..]}else{break}}
  for target in links {let found:Option<String>=c.query_row("SELECT id FROM graph_nodes WHERE lower(title)=?1 AND kind='note' LIMIT 1",params![target],|r|r.get(0)).optional()?;if let Some(target_id)=found{if target_id!=note_id{let edge=format!("wikilink-{}-{}",note_id,target_id);c.execute("INSERT OR IGNORE INTO graph_edges(id,source_id,target_id,relation) VALUES(?1,?2,?3,'wikilink')",params![edge,note_id,target_id])?;}}}
  c.execute("DELETE FROM graph_edges WHERE relation='wikilink' AND source_id IN (SELECT id FROM graph_nodes WHERE kind='note' AND id NOT LIKE 'document-%')",[])?;
  let mut all=c.prepare("SELECT id,title,content FROM graph_nodes WHERE kind='note'")?;
  let rows=all.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?)))?.collect::<Result<Vec<_>>>()?;drop(all);
  let title_map:std::collections::HashMap<String,String>=rows.iter().map(|(id,title,_)|(title.to_lowercase(),id.clone())).collect();
  for (source,_,body) in rows {if source.starts_with("document-"){continue}let mut rest=body.as_str();while let Some(start)=rest.find("[["){rest=&rest[start+2..];if let Some(end)=rest.find("]]"){let target=rest[..end].split('|').next().unwrap_or("").trim().to_lowercase();if let Some(target_id)=title_map.get(&target){if target_id!=&source{let edge=format!("wikilink-{}-{}",source,target_id);c.execute("INSERT OR IGNORE INTO graph_edges(id,source_id,target_id,relation) VALUES(?1,?2,?3,'wikilink')",params![edge,source,target_id])?;}}rest=&rest[end+2..]}else{break}}}
  c.query_row("SELECT id,title,kind,content,created_at FROM graph_nodes WHERE id=?1",params![note_id],|r|Ok(GraphNode{id:r.get(0)?,title:r.get(1)?,kind:r.get(2)?,content:r.get(3)?,created_at:r.get(4)?}))
 }
 pub fn delete_note(&self,id:&str)->Result<usize>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  c.execute("DELETE FROM graph_nodes WHERE id=?1 AND kind='note' AND id NOT LIKE 'document-%'",params![id])
 }
 pub fn index_document(&self,path:&str,name:&str,kind:&str,hash:&str,size:i64,content:&str)->Result<String>{
  let id=format!("doc-{}",hex::encode(Sha256::digest(path.as_bytes())));
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  let old_hash:Option<String>=c.query_row("SELECT content_hash FROM documents WHERE file_path=?1",params![path],|r|r.get(0)).optional()?;
  if old_hash.as_deref()!=Some(hash){let old_id:Option<String>=c.query_row("SELECT id FROM documents WHERE file_path=?1",params![path],|r|r.get(0)).optional()?;if let Some(old_id)=old_id{c.execute("DELETE FROM document_embeddings WHERE document_id=?1",params![old_id])?;}}
  c.execute("INSERT INTO documents(id,file_path,file_name,file_type,content_hash,status,file_size,indexed_at,updated_at) VALUES(?1,?2,?3,?4,?5,'indexed',?6,CURRENT_TIMESTAMP,CURRENT_TIMESTAMP) ON CONFLICT(file_path) DO UPDATE SET file_name=excluded.file_name,file_type=excluded.file_type,content_hash=excluded.content_hash,status='indexed',file_size=excluded.file_size,indexed_at=CURRENT_TIMESTAMP,updated_at=CURRENT_TIMESTAMP",params![id,path,name,kind,hash,size])?;
  let actual_id:String=c.query_row("SELECT id FROM documents WHERE file_path=?1",params![path],|r|r.get(0))?;
  c.execute("INSERT INTO document_content(document_id,content) VALUES(?1,?2) ON CONFLICT(document_id) DO UPDATE SET content=excluded.content,updated_at=CURRENT_TIMESTAMP",params![actual_id,content])?;
  c.execute("DELETE FROM document_fts WHERE document_id=?1",params![actual_id])?;
  c.execute("INSERT INTO document_fts(document_id,file_name,content) VALUES(?1,?2,?3)",params![actual_id,name,content])?;
  c.execute("INSERT INTO graph_nodes(id,title,kind,content) VALUES(?1,?2,'note',?3) ON CONFLICT(id) DO UPDATE SET title=excluded.title,content=excluded.content,updated_at=CURRENT_TIMESTAMP",params![format!("document-{actual_id}"),std::path::Path::new(name).file_stem().and_then(|v|v.to_str()).unwrap_or(name),content.chars().take(5000).collect::<String>()])?;
  c.execute("DELETE FROM graph_edges WHERE source_id=?1 AND relation='wikilink'",params![format!("document-{actual_id}")])?;
  let mut links=Vec::new();let mut rest=content;
  while let Some(start)=rest.find("[["){rest=&rest[start+2..];if let Some(end)=rest.find("]]"){let target=rest[..end].split('|').next().unwrap_or("").trim();if !target.is_empty(){links.push(target.to_lowercase());}rest=&rest[end+2..];}else{break}}
  for target in links {let found:Option<String>=c.query_row("SELECT id FROM graph_nodes WHERE lower(title)=?1 AND kind='note' LIMIT 1",params![target],|r|r.get(0)).optional()?;if let Some(target_id)=found{if target_id!=format!("document-{actual_id}"){let edge_id=format!("wikilink-{}-{}",actual_id,target_id);c.execute("INSERT OR IGNORE INTO graph_edges(id,source_id,target_id,relation) VALUES(?1,?2,?3,'wikilink')",params![edge_id,format!("document-{actual_id}"),target_id])?;}}}
  Ok(actual_id)
 }
 pub fn search_documents(&self,query:&str,limit:i64)->Result<Vec<(String,String,String)>>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  let mut s=c.prepare("SELECT d.id,d.file_name,substr(dc.content,1,1200) FROM document_fts f JOIN documents d ON d.id=f.document_id JOIN document_content dc ON dc.document_id=d.id WHERE document_fts MATCH ?1 ORDER BY rank LIMIT ?2")?;
  let rows=s.query_map(params![query,limit],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
  rows.collect()
 }
 pub fn store_embedding(&self,id:&str,model:&str,vector_json:&str)->Result<()>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  c.execute("INSERT INTO document_embeddings(document_id,model,vector_json) VALUES(?1,?2,?3) ON CONFLICT(document_id) DO UPDATE SET model=excluded.model,vector_json=excluded.vector_json,updated_at=CURRENT_TIMESTAMP",params![id,model,vector_json])?;Ok(())
 }
 pub fn documents_for_embedding(&self,model:&str)->Result<Vec<(String,String)>>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  let mut s=c.prepare("SELECT d.id,dc.content FROM documents d JOIN document_content dc ON dc.document_id=d.id LEFT JOIN document_embeddings e ON e.document_id=d.id WHERE (e.document_id IS NULL OR e.model<>?1) AND d.status='indexed' LIMIT 100")?;
  let rows=s.query_map(params![model],|r|Ok((r.get(0)?,r.get(1)?)))?;rows.collect()
 }
 pub fn semantic_search(&self,query_vector:&[f32],model:&str,limit:usize)->Result<Vec<(String,String,String,f32)>>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  let mut stmt=c.prepare("SELECT d.id,d.file_name,dc.content,e.vector_json FROM document_embeddings e JOIN documents d ON d.id=e.document_id JOIN document_content dc ON dc.document_id=d.id WHERE e.model=?1")?;
  let rows=stmt.query_map(params![model],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?)))?;
  let mut scored=Vec::new();
  for row in rows {let (id,name,content,json)=row?;let vector:Vec<f32>=match serde_json::from_str(&json){Ok(v)=>v,Err(_)=>continue};if vector.len()!=query_vector.len()||vector.is_empty(){continue}
   let dot:f32=vector.iter().zip(query_vector).map(|(a,b)|a*b).sum();let na:f32=vector.iter().map(|v|v*v).sum::<f32>().sqrt();let nb:f32=query_vector.iter().map(|v|v*v).sum::<f32>().sqrt();if na>0.0&&nb>0.0{scored.push((id,name,content,dot/(na*nb)))}
  }
  scored.sort_by(|a,b|b.3.partial_cmp(&a.3).unwrap_or(std::cmp::Ordering::Equal));scored.truncate(limit);Ok(scored)
 }
 pub fn add_watched_folder(&self,path:&str)->Result<()>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  c.execute("INSERT INTO watched_folders(path) VALUES(?1) ON CONFLICT(path) DO UPDATE SET enabled=1",params![path])?;Ok(())
 }
 pub fn watched_folders(&self)->Result<Vec<String>>{
  let c=self.connection.lock().map_err(|_|rusqlite::Error::InvalidQuery)?;
  let mut s=c.prepare("SELECT path FROM watched_folders WHERE enabled=1 ORDER BY path")?;
  let rows=s.query_map([],|r|r.get(0))?;rows.collect()
 }
}
pub fn database_path()->PathBuf{ProjectDirs::from("com","SecondBrainLocal","SBL").expect("Diretório de dados do usuário indisponível").data_dir().join("sbl_database.sqlite")}
