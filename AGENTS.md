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

## Terceira opiniao: Qwen local

Para revisao de codigo, arquitetura e depuracao, consulte tambem o Qwen local
(Qwen2.5-Coder-14B-Instruct Q4_K_M, gratis, sem rede):

```bash
./scripts/ask-qwen.py "pergunta"
./scripts/ask-qwen.py --files AGENTS.md,scripts/ask-gemini.py "revise esses arquivos"
QWEN_MODEL=/var/tmp/models/qwen2.5-coder-7b-q4km.gguf ./scripts/ask-qwen.py "pergunta rapida"
```

- O servidor e' gerenciado por `scripts/qwen-server.sh` (`start|stop|status`, porta 8081).
- Modelos em `/var/tmp/models/`: 14B Q4_K_M (padrao, ~3.8 tok/s) e 7B Q4_K_M (rapido, ~5.9 tok/s).
- Sem tool calling: anexe os arquivos com `--files` (snapshot somente leitura).
- Contexto fixo em `.openhands/qwen/context.md`; consultas em `.openhands/qwen/transcript.md`.

Quando houver divergencia entre as tres opinioes, apresente as posicoes e decida
explicitamente, sem esconder o conflito.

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
