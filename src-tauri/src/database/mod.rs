use directories::ProjectDirs;
use rusqlite::{params, Connection, Result};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Database { connection: Mutex<Connection> }

#[derive(Serialize, Clone)]
pub struct GraphNode { pub id:String, pub title:String, pub kind:String, pub content:String, pub created_at:String }
#[derive(Serialize, Clone)]
pub struct GraphEdge { pub id:String, pub source_id:String, pub target_id:String, pub relation:String }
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
  INSERT OR IGNORE INTO schema_migrations(version) VALUES(1); INSERT OR IGNORE INTO schema_migrations(version) VALUES(2);")?;
  Ok(Self{connection:Mutex::new(connection)})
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
}
pub fn database_path()->PathBuf{ProjectDirs::from("com","SecondBrainLocal","SBL").expect("Diretório de dados do usuário indisponível").data_dir().join("sbl_database.sqlite")}
