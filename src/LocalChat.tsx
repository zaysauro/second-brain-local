import{useEffect,useState}from"react";
import{invoke}from"@tauri-apps/api/core";
import{Send,Wifi,WifiOff,BrainCircuit,Plus,MessageSquare}from"lucide-react";
type Status={available:boolean;models:string[];error:string|null};
type Message={id:string;conversation_id:string;role:"user"|"assistant";content:string;created_at:string};
function newId(){return typeof crypto!=="undefined"&&"randomUUID"in crypto?crypto.randomUUID():String(Date.now())+"-"+Math.random().toString(36).slice(2)}
export default function LocalChat(){
 const[status,setStatus]=useState<Status>({available:false,models:[],error:null});
 const[model,setModel]=useState("qwen3.5:9b");
 const[embeddingModel,setEmbeddingModel]=useState("nomic-embed-text");
 const[conversationId,setConversationId]=useState(()=>localStorage.getItem("sbl-chat-conversation")||newId());
 const[messages,setMessages]=useState<Message[]>([]);
 const[question,setQuestion]=useState("");
 const[busy,setBusy]=useState(false);
 const[error,setError]=useState("");
 useEffect(()=>{localStorage.setItem("sbl-chat-conversation",conversationId);void invoke<Message[]>("list_chat_history",{conversationId}).then(setMessages).catch(e=>setError(String(e)));},[conversationId]);
 useEffect(()=>{void invoke<Status>("ollama_status").then(s=>{setStatus(s);if(s.models.length&&!s.models.includes(model))setModel(s.models[0])}).catch(e=>setError(String(e)))},[]);
 const fresh=()=>{const id=newId();setConversationId(id);setMessages([]);setError("")};
 const ask=async()=>{if(!question.trim())return;const q=question.trim();setBusy(true);setError("");try{const answer=await invoke<string>("ask_local_brain",{question:q,model,embeddingModel,conversationId});const now=new Date().toISOString();setMessages(old=>[...old,{id:"local-user-"+now,conversation_id:conversationId,role:"user",content:q,created_at:now},{id:"local-assistant-"+now,conversation_id:conversationId,role:"assistant",content:answer,created_at:now}]);setQuestion("")}catch(e){setError(String(e))}finally{setBusy(false)}};
 return <div className="content"><div className="heading"><div><label>INTELIGÊNCIA PRIVADA</label><h1>Chat com memória</h1><p>Converse com seus documentos e memórias confirmadas. O histórico fica no banco local.</p></div><div className="chat-heading-actions"><span className="pill">{status.available?<><Wifi size={14}/> Ollama conectado</>:<><WifiOff size={14}/> Ollama offline</>}</span><button className="ghost-btn" onClick={fresh}><Plus size={14}/> Nova conversa</button></div></div>
 <div className="panel chat-panel"><div className="chat-model"><BrainCircuit size={18}/><label>Modelo de conversa</label><select value={model} onChange={e=>setModel(e.target.value)}>{status.models.length?status.models.map(m=><option key={m}>{m}</option>):<option value={model}>{model} (instale no Ollama)</option>}</select><button className="ghost-btn" onClick={()=>void invoke<Status>("ollama_status").then(setStatus)}>Verificar Ollama</button></div>
 <div className="chat-model"><label>Modelo de embeddings</label><input value={embeddingModel} onChange={e=>setEmbeddingModel(e.target.value)}/></div>
 <div className="chat-thread">{messages.length?messages.map(m=><article key={m.id} className={"chat-message "+m.role}><span>{m.role==="user"?"Você":"Second Brain"}</span><p>{m.content}</p></article>):<div className="empty"><MessageSquare size={30}/><b>Comece uma conversa</b><span>O contexto inclui documentos relevantes, memórias confirmadas e as últimas mensagens desta conversa.</span></div>}{busy&&<div className="chat-message assistant"><span>Second Brain</span><p>Consultando sua base local…</p></div>}</div>
 <form className="chat-input" onSubmit={e=>{e.preventDefault();void ask()}}><textarea value={question} onChange={e=>setQuestion(e.target.value)} placeholder="Pergunte algo sobre seus documentos e memórias…" rows={3}/><button className="primary-btn" disabled={busy||!question.trim()||!status.available}><Send size={15}/> Enviar</button></form>
 {error&&<div className="notice">{error}</div>}{!status.available&&<div className="notice">Ollama não foi detectado em 127.0.0.1:11434. Instale/inicie o Ollama e baixe um modelo, por exemplo <code>ollama pull qwen3.5:9b</code>.</div>}</div></div>
}