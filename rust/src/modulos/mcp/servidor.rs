//! O servidor MCP por stdio, com o SDK oficial (`rmcp`). Só traduz o protocolo: a lógica
//! (interruptor, auditoria, leitura e propostas) está em `ferramentas`.

use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation, InitializeResult,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, Tool, ToolAnnotations,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::{ErrorData, ServerHandler, ServiceExt};

use super::ferramentas;

// #region Servidor
/// O servidor (sem estado: cada chamada lê de novo).
#[derive(Clone, Default)]
pub struct Servidor;

// As ferramentas no formato do protocolo
pub fn ferramentas_mcp() -> Vec<Tool> {
    ferramentas::definicoes()
        .into_iter()
        .map(|d| {
            let esquema = d.esquema.as_object().cloned().unwrap_or_default();
            let mut anotacoes = ToolAnnotations::new();
            anotacoes.read_only_hint = Some(d.so_leitura);
            anotacoes.destructive_hint = Some(false);
            anotacoes.open_world_hint = Some(false);
            Tool::new(d.nome, d.descricao, Arc::new(esquema)).with_annotations(anotacoes)
        })
        .collect()
}

impl ServerHandler for Servidor {
    // Nome, capacidades e as instruções para o assistente
    fn get_info(&self) -> InitializeResult {
        InitializeResult::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("muralha", env!("CARGO_PKG_VERSION")))
            .with_instructions(format!(
                "Muralha: painel de proteção do Linux. Ferramentas só de leitura; propor_mudanca só cria um pedido que o dono aplica na tela. {}",
                ferramentas::AVISO
            ))
    }

    // A lista das ferramentas
    async fn list_tools(
        &self,
        _pedido: Option<PaginatedRequestParams>,
        _contexto: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(ferramentas_mcp()))
    }

    // Uma chamada: roda fora do laço do tokio (lê D-Bus e disco) e devolve JSON em texto
    async fn call_tool(
        &self,
        pedido: CallToolRequestParams,
        _contexto: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let nome = pedido.name.to_string();
        let argumentos = pedido.arguments.map(serde_json::Value::Object).unwrap_or(serde_json::Value::Null);
        let r = tokio::task::spawn_blocking(move || ferramentas::chamar(&nome, &argumentos))
            .await
            .unwrap_or_else(|_| Err("Falha interna ao executar a ferramenta.".into()));
        let resultado = match r {
            Ok(v) => CallToolResult::success(vec![ContentBlock::text(serde_json::to_string_pretty(&v).unwrap_or_default())]),
            Err(e) => CallToolResult::error(vec![ContentBlock::text(e)]),
        };
        Ok(CallToolResponse::Complete(resultado))
    }
}
// #endregion

// #region Execução
// `muralha --mcp`: serve por stdio até o cliente fechar. Este processo nunca aplica nada.
pub fn rodar() -> std::process::ExitCode {
    crate::compartilhado::conexao::somente_leitura();
    if crate::compartilhado::conexao::simulacao_pedida() {
        crate::compartilhado::conexao::usar_simulacao();
    }
    let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("muralha --mcp: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let r: Result<(), String> = runtime.block_on(async {
        let servico = Servidor.serve(rmcp::transport::stdio()).await.map_err(|e| e.to_string())?;
        servico.waiting().await.map_err(|e| e.to_string())?;
        Ok(())
    });
    crate::modulos::vigia::servico::limpar_exemplo_deste_processo();
    match r {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("muralha --mcp: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
// #endregion
