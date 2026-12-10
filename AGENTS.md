# AGENTS.md

## Parceria com o Gemini

O Gemini e' a segunda opiniao do projeto e trabalha em equipe com o agente.
Consulte-o **sempre** que houver duvida, requisito ambiguo, decisao de arquitetura
ou problema que nao fecha na primeira tentativa. O agente continua responsavel
por executar, testar e manter o repositorio; o Gemini apenas aconselha.

```bash
./scripts/ask-gemini.py "pergunta objetiva, com o contexto necessario"
echo "contexto longo + pergunta" | ./scripts/ask-gemini.py -
./scripts/ask-gemini.py --model gemini-2.5-flash "pergunta"
```

- A chave fica em `GEMINI_API_KEY` ou em `~/.vunes/gemini.key` (nunca no repositorio).
- O contexto fixo do time esta em `.openhands/gemini/context.md` e e' enviado automaticamente.
- As consultas ficam registradas em `.openhands/gemini/transcript.md`.
- Se o Gemini falhar (cota/rede), tente outro modelo com `--model`; se nenhum funcionar,
  avise o usuario e peca uma chave nova.
- Traga a resposta do Gemini separada da sua conclusao, e diga onde concorda ou diverge.

## Terceira opiniao: GLM-5.3-Flash (nuvem)

O GLM-5.3-Flash (Z.ai/OpenRouter, 320B-A18B, contexto de 1M) e' a terceira opiniao
do time: revisao profunda de codigo e arquitetura, com espaco para colar varios
arquivos. Precisa de chave de API; sem chave o script falha com instrucao clara.

```bash
./scripts/ask-glm.py "pergunta"
./scripts/ask-glm.py --files crates/vunes-ffi/src/lib.rs "revise este arquivo"
```

- Chave em `GLM_API_KEY` (ou `ZAI_API_KEY`/`OPENROUTER_API_KEY`) ou em
  `~/.vunes/glm.key` (chmod 600, nunca no repositorio).
- Endpoint padrao Z.ai; com chave OpenRouter usa `https://openrouter.ai/api/v1`.
  `GLM_BASE_URL` e `GLM_MODEL` sobrescrevem.
- Contexto fixo `.openhands/glm/context.md`; consultas em `.openhands/glm/transcript.md` (gitignored).
- Custo de referencia: ~US$0,15/1M entrada e US$0,50/1M saida na Z.ai; uma revisao custa centavos.
- Se a chave faltar, expirar (401) ou estourar cota, avise o usuario e use o fallback local.

### Fallback local: Qwen

Sem rede ou sem chave, use o Qwen local (gratis, offline):

```bash
./scripts/ask-qwen.py "pergunta"
./scripts/ask-qwen.py --files AGENTS.md,scripts/ask-gemini.py "revise esses arquivos"
QWEN_MODEL=/var/tmp/models/qwen2.5-coder-7b-q4km.gguf ./scripts/ask-qwen.py "pergunta rapida"
```

- Servidor gerenciado por `scripts/qwen-server.sh` (`start|stop|status`, porta 8081).
- Modelos em `/var/tmp/models/`: 14B Q4_K_M (padrao) e 7B Q4_K_M (rapido).
- Sem tool calling: anexe arquivos com `--files`. Use o 7B para arquivos grandes.
- `/var/tmp` e' efemero: rodar `scripts/setup-qwen.sh` se o container for recriado.

## Projeto

Vunes-Engine e' uma game engine 2D open-source (Apache-2.0): core em Rust,
scripting/jogos em C#, editor desktop nativo e servidor MCP proprio. O escopo e as
decisoes estao em `docs/roadmap.md` e `docs/adr/`. Nao reproduzir Unity/Godot.

## Build e testes

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p vunes-ffi
dotnet test dotnet/Vunes.Tests/Vunes.Tests.csproj
dotnet run --project dotnet/Vunes.Samples.Hello
```

- `DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1` e' necessario para o CLI do .NET neste
  ambiente (falta libicu); os apps ja usam `InvariantGlobalization`.
- Toolchains: `~/.cargo/bin` (Rust 1.100) e `~/.dotnet` (SDK 8.0.428).
- O runtime C# acha `libvunes_ffi` subindo ate `target/debug`; `VUNES_NATIVE_LIB`
  sobrescreve o caminho.

## Invariantes de arquitetura

- `vunes-core` nao usa `unsafe`, nem depende de plataforma/graficos.
- Toda funcao do C ABI e' panic-safe, valida ponteiros e reporta erro via
  `vunes_engine_last_error`.
- Formatos `vunes.scene/v1` e `vunes.project/v1` sao validados na carga; mudanca
  de formato exige nova versao e migracao.
- Ferramentas MCP de escrita exigem `confirm: true`, revalidam e gravam de forma
  atomica; nada de comandos genericos de filesystem.
- Nao declarar suporte a plataforma sem teste real nela.
- Nao apresentar placeholder como feature pronta.

## Documentacao

`docs/architecture.md`, `docs/getting-started.md`, `docs/csharp-api.md`,
`docs/mcp.md`, `docs/roadmap.md`, `docs/team.md`, `docs/adr/`.
