# ARA 469 · Alicerce

![Demo do ARA 469](assets/demo.gif)

![Logo](assets/logo.svg)

**A base, conferida antes da obra.**

Auditor local de infraestrutura como código (Terraform/OpenTofu) da
família ARA 4xx: ferramentas de dev locais e privadas, cada número um
agente especialista que roda na sua máquina, sem mandar seu código pra
nuvem.

O Alicerce lê os arquivos `.tf` e `.tfvars` do seu projeto com um
parser HCL textual próprio, inventaria providers, resources, data,
modules, variables e outputs, e aponta o que costuma derrubar a obra
depois do `apply`: porta aberta para a internet inteira, bucket
público, banco sem criptografia e sem backup, segredo sem
`sensitive`, provider e módulo sem versão pinada, backend local em
projeto de equipe, `count` endereçado por índice e output expondo
segredo.

**Ele só lê texto.** Nunca roda `terraform`, nunca acessa a rede,
nunca toca em state remoto. Se houver um `.tfstate` local na pasta,
conta apenas quantos recursos gerenciados existem nele — valores
nunca são lidos nem impressos.

![Print da maquete](assets/print.png)

![Gráfico de achados por recurso](assets/grafico.svg)

## A demo: a loja com a base torta

```console
$ ./bin/ara469 demo
ARA 469 · Alicerce — demo com o exemplo embutido

Arquivos lidos: 3 · linhas: 67
Inventário: 4 resource(s), 0 data, 1 module(s), 3 variable(s), 2 output(s), 1 provider(s)

[ALTO] Aberto para a internet inteira — main.tf:20 (aws_security_group.web)
  cidr_blocks = ["0.0.0.0/0"]
  ...
[ALTO] Bucket/objeto público por ACL — main.tf:26 (aws_s3_bucket.assets)
[ALTO] Banco acessível publicamente — main.tf:32 (aws_db_instance.principal)
[ALTO] Variável de segredo sem sensitive — variables.tf:1 (variable.db_password)
[ALTO] Output expondo segredo — outputs.tf:2 (output.senha_banco)
...

Resumo: 17 achado(s) — 6 alto(s), 6 médio(s), 5 baixo(s).
Nota do alicerce: 23/100 — não concretar: risco estrutural.
```

Os três arquivos da demo (`main.tf`, `variables.tf`, `outputs.tf`)
estão em [`exemplo/`](exemplo/) e um teste garante que nunca divergem
do exemplo embutido. Valores-âncora: **17 achados (6 altos, 6 médios,
5 baixos), nota 23/100**; por recurso, `aws_db_instance.principal`
concentra 4 achados, `aws_s3_bucket.assets` 3,
`aws_security_group.web` 2 e `aws_instance.app` 1.

## Como rodar

Requer apenas o toolchain Rust (`cargo`); **zero crates externas**,
nada é baixado.

```console
./bin/ara469 demo            # audita o exemplo embutido
./bin/ara469 scan exemplo    # audita uma pasta (ou um arquivo .tf)
./bin/ara469 scan .          # audita o projeto atual
./bin/ara469 serve           # maquete web em http://127.0.0.1:4690/
./bin/ara469 grafico         # regenera assets/grafico.svg
./bin/ara469 help            # ajuda (também --help)
```

O lançador `bin/ara469` usa o binário de release se ele já existir;
senão compila com o cargo do sistema. Com `make`: `make test`,
`make demo`, `make serve`, `make grafico`, `make check` (testes +
gráfico byte a byte).

## O que ele confere

| Regra | Risco | O que pega |
|---|---|---|
| `publico` | alto | `0.0.0.0/0`/`::/0`, ACL `public-read`, `publicly_accessible = true`, `Principal = "*"` |
| `sem-criptografia` | alto/médio/baixo | RDS/EBS/S3/DynamoDB sem criptografia em repouso declarada |
| `segredo-sem-sensitive` | alto | variável com cara de segredo sem `sensitive = true` |
| `output-segredo` | alto | output expondo segredo sem `sensitive = true` |
| `sem-backup` | médio/baixo | RDS sem `backup_retention_period` positivo, DynamoDB sem PITR |
| `provider-sem-pin` | médio | provider sem `version` em `required_providers` |
| `backend-local` | médio | backend `local` ou nenhum backend em projeto com cara de equipe |
| `count-fragil` | médio | `count` + `count.index` (renumera e recria ao tirar do meio) |
| `modulo-sem-versao` | médio | módulo remoto sem `version` (módulo local `./` não acusa) |
| `variavel-nao-declarada` | médio | `var.x` usado sem `variable "x"` |
| `sem-tags` | baixo | recurso tagueável sem `tags`/`labels` |
| `variavel-sem-tipo` | baixo | variável sem `type` |
| `variavel-nao-usada` | baixo | variável declarada que ninguém usa |

A nota começa em 100 e desconta 8 por achado alto, 4 por médio e 1
por baixo (piso 0): 90+ *alicerce firme*, 70+ *obra liberada com
ressalvas*, 40+ *revisar antes de concretar*, abaixo disso *não
concretar: risco estrutural*.

## Maquete web e API

`./bin/ara469 serve` abre a maquete arquitetônica em
**http://127.0.0.1:4690/** — só localhost, sem CDN nem fontes
externas. Prédios de papelão sobre a prancheta, um por recurso, com
altura proporcional aos achados e telhado colorido pelo pior risco;
cones laranja nos prédios com achado alto, grua girando devagar,
placa de obra com o alvará (a nota) e fita zebrada. Clicar num
prédio abre a ficha do recurso; dá para colar um trecho de `.tf` e
conferir na hora.

API JSON:

- `GET /api/saude` → `{"ok":true,...}`
- `GET /api/demo` → relatório completo da demo
- `POST /api/scan` com `{"codigo": "...", "nome": "main.tf"}` →
  relatório do trecho (400 sem `codigo`, 404 em caminho desconhecido,
  405 em método errado)

O relatório traz inventário, ficha por recurso e cada achado com
regra, risco, arquivo:linha, trecho, mensagem e correção sugerida.

## Testes

```console
cargo test        # ou make test
```

16 testes de integração cobrem as âncoras da demo (inventário,
achados por regra e por recurso, nota), projeto arrumado sem
achados, comentários e strings que não enganam o parser, backend
local explícito, variável usada sem declarar, módulo local,
`for_each` no lugar de `count`, backup zerado, `.tfstate` só com
contagem de metadados (segredo do state nunca aparece na saída),
gráfico determinístico byte a byte, JSON e rotas da API
(200/400/404/405).

## Estrutura

```
bin/ara469          lançador executável
src/main.rs         CLI demo/scan/serve/grafico/help
src/nucleo.rs       parser HCL textual, inventário e regras
src/exemplo.rs      exemplo embutido da demo (= exemplo/)
src/web.rs          servidor 127.0.0.1:4690 e a página da maquete
src/json.rs         JSON mínimo (saída e corpo do /api/scan)
src/grafico.rs      gráfico SVG gerado pelo próprio código
exemplo/            main.tf, variables.tf, outputs.tf da demo
tests/integracao.rs testes
tools/make_assets.py gera print.png e demo.gif (PIL, valores reais)
assets/             logo, gráfico, print e GIF
```

## Limitações honestas

- É um **parser HCL textual**, não o Terraform: não avalia
  expressões, não resolve variáveis nem módulos, e um `0.0.0.0/0`
  citado dentro de uma string de descrição pode acusar. Não
  substitui `terraform plan`, `terraform validate` nem um scanner
  completo como o checkov — é a conferência rápida da base, antes da
  obra.
- As regras conhecem os recursos mais comuns (principalmente AWS,
  com alguns Azure/GCP na lista de tags); recurso fora da lista só
  entra no inventário e nas regras genéricas (público, `count`).
- "Sem criptografia/backup/tags" significa *não declarado nos
  arquivos lidos*: `default_tags` do provider, por exemplo, não é
  resolvido e pode gerar um falso "sem tags".
- O `.tfstate`, quando presente, contribui só com a contagem de
  recursos gerenciados; nenhum valor dele é lido para o relatório.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
