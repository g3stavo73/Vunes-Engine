# Vunes Engine — Project Foundation & Development (brief do usuario)

Objetivo: engine 2D independente e leve, com desenvolvimento de jogos em C#.
Deve ter arquitetura, runtime, editor, ferramentas e integracao MCP proprios.
Nao clonar Unity/Godot/Unreal; usar praticas existentes como referencia.

Direcao tecnica inicial:
- Rust: implementacao do core.
- C#: linguagem principal de scripting/game dev.
- Graficos: abstracao de renderizacao cross-platform.
- MCP: Model Context Protocol para desenvolvimento assistido por IA.
- Editor: aplicativo desktop nativo, preferencialmente com framework C#.

Subsistemas a avaliar (nao implementar todos de uma vez): core, rendering, cenas 2D,
entidades/componentes, runtime C#, input, audio, assets, recursos, fisica/colisao,
animacao, UI, serializacao, diagnostico, gerenciamento de projeto, build/export.

Requisitos: API C# consistente e documentada; editor com features reais (nada decorativo);
MCP server dedicado com tools/resources, schemas, validacao, erros uteis, permissoes e
sem operacoes destrutivas silenciosas; testes automatizados; build sempre verde;
documentacao refletindo a implementacao real; Windows/Linux/macOS sem alegar suporte
nao testado.

Metodo: inspecionar o repo, preservar o que for util, plano tecnico com marcos, implementar
incrementalmente, compilar e testar com frequencia, commitar/push na branch atual.
