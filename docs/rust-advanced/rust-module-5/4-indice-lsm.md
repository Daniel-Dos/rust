---
sidebar_position: 4
sidebar_label: 4. Índice LSM
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Índice LSM e compactação

## Objetivo

- explicar memtable, SSTable, índice esparso e tombstones;
- comparar LSM com B-tree pelo custo de escrita e leitura;
- implementar busca do mais novo para o mais antigo com `BTreeMap` e
  `binary_search`;
- compactar tabelas preservando a versão mais recente e descartando
  tombstones com segurança.

## O problema do índice em disco

<LessonFigure
    name="match"
    alt="Ferris operando uma máquina de triagem que organiza cartões em pilhas ordenadas e depois junta pilhas antigas, representando memtable, SSTables e compactação."
    caption="LSM escreve em ordem e adia a organização: flush gera tabelas imutáveis e a compactação junta versões."
    size="small"
    align="right"
/>

O WAL resolve durabilidade, mas não resolve consulta. Encontrar uma chave
relendo o log inteiro é `O(n)` a cada `get`. Um índice em disco mantém os dados
ordenados para busca rápida. A pergunta de arquitetura é quando pagar o custo
de reorganizar:

- **B-tree** (como em bancos relacionais) atualiza páginas no lugar. A página
  é um bloco ordenado; inserir pode dividir a página e reequilibrar a árvore.
  Ler é rápido e previsível, mas cada escrita pode gerar várias gravações
  aleatórias e páginas sujas.
- **LSM** (Log-Structured Merge-tree, usada em RocksDB, LevelDB e Cassandra)
  transforma escritas em appends sequenciais e adia a organização para
  compactações em segundo plano. A memória recebe as escritas; quando enche,
  o conjunto ordenado é despejado em um arquivo imutável. Ler pode consultar
  várias tabelas, mas escrever é barato.

O `armazem` já tem um WAL sequencial. Um LSM encaixa naturalmente como a
camada de índice que transforma esse log em arquivos ordenados para leitura.

## As peças

**Memtable.** Um `BTreeMap` em memória recebe as escritas mais recentes. Se o
processo cair antes do flush, o WAL ainda tem os registros para reconstruí-la.

**SSTable.** Quando a memtable fica grande, ela é gravada inteira como um
arquivo ordenado e imutável de pares chave-valor. Imutável é a parte
importante: leidores nunca veem a tabela mudando, e escritas futuras vão para
a memtable e para uma tabela nova. A tabela é dividida em blocos (por exemplo,
4 KiB no disco real) e guarda um **índice esparso**: para cada bloco, a
primeira chave e o deslocamento. Para buscar, o leitor escolhe pelo índice o
bloco que pode conter a chave e faz busca binária só dentro dele.

**Tombstone.** Como não se apaga um pedaço de uma tabela imutável, um
`delete` grava uma entrada especial que significa "não existe". Na busca, o
tombstone encontrado numa tabela mais nova vence o valor antigo de uma tabela
mais velha. Só na compactação, quando não há tabela mais antiga por baixo, o
tombstone pode ser descartado.

**Compactação.** Junta várias SSTables em uma só. Percorre da mais antiga
para a mais nova (ou faz merge ordenado) para que a versão mais recente
prevaleça. Depois de tudo junto, entradas sobrescritas somem e tombstones
sem tabela antiga abaixo podem sair.

```mermaid
flowchart TD
    accTitle: Estrutura de um LSM e caminho de leitura
    accDescr: A escrita entra na memtable ordenada. Quando a memtable faz flush, vira uma SSTable imutável com blocos e índice esparso. Várias SSTables são compactadas em uma. A leitura procura primeiro na memtable e depois nas SSTables, da mais nova para a mais antiga, até achar valor ou tombstone.
    Escrita["put / delete"] --> Mem["Memtable<br/>BTreeMap"]
    Mem -->|"flush"| SST["SSTable imutável<br/>blocos ordenados + índice esparso"]
    SST -->|"compactação"| Nova["SSTable compactada<br/>versões antigas removidas"]
    Leitura["get(chave)"] --> Mem
    Leitura -->|"não está na memtable"| Nova
    Leitura -->|"nem nas novas"| Velha["SSTable mais antiga"]
    Nova -->|"achou valor ou tombstone"| Fim["Retorna resultado"]
    Velha --> Fim
```

A ordem de leitura é a ordem de recência. Primeiro a memtable, depois a
SSTable mais nova, depois as mais antigas. O primeiro valor encontrado é o
mais recente. O primeiro tombstone encontrado também encerra a busca com
"ausente", mesmo que exista valor em uma tabela antiga.

## Exemplo executável

<InteractiveCodeSnippet
    src="code/mod23/lsm.rs"
    allowExecute={true}
    allowEdit={true} />

O exemplo usa blocos de duas entradas para o índice esparso aparecer. Ele faz
dois flushes: o primeiro com `a`, `b`, `c`, `d`; o segundo com `b` atualizado,
`c` como tombstone e `e` novo. Depois consulta quatro chaves e compacta.

Saída:

```text
flush 1: 4 entradas, indice=["a", "c"]
flush 2: 3 entradas, indice=["b", "e"]
get(a) = "1"
get(b) = "20"
get(c) = ausente/tombstone
get(e) = "5"
compactacao: 7 entradas em 2 tabelas -> 4 em 1
get(b) depois = "20"
get(c) depois = ausente/tombstone
```

No índice esparso do primeiro flush, `["a", "c"]` significa que o bloco 0
começa em `a` e o bloco 1 começa em `c`. Para procurar `b`, a última chave do
índice menor ou igual a `b` é `a`, então o bloco certo é o 0. Para procurar
`d`, o índice aponta para o bloco 1. O `partition_point` da biblioteca padrão
faz essa conta sem laço manual.

Na compactação, as sete entradas das duas tabelas viram quatro: `a`, `b`
(com o valor novo `"20"`), `d` e `e`. O tombstone de `c` some porque não há
mais tabela antiga abaixo que pudesse guardar um valor de `c`. Se ainda
houvesse um nível mais antigo, o tombstone precisaria ficar até a chave ser
removida também de lá.

## Erros comuns

- **Descartar tombstone cedo demais.** Se a compactação remove o tombstone de
  `c` mas uma SSTable antiga ainda tem `c`, a leitura volta a achar o valor
  antigo. Tombstone só morre quando não existe tabela mais velha que possa
  conter a chave.
- **Ler da mais antiga para a mais nova.** A primeira versão encontrada seria
  a obsoleta. A ordem de busca precisa ser a de recência.
- **Índice esparso apontando para o bloco seguinte.** O bloco correto é o
  último cuja primeira chave é menor ou igual à chave procurada. Usar o
  primeiro maior que a chave pula o bloco que a contém.
- **Confundir chave ausente com tombstone.** Na busca interna, são situações
  diferentes: `None` significa "esta tabela não tem essa chave, continue na
  mais antiga"; `Some(None)` significa "existe tombstone, pare e responda
  ausente".
- **Achar que LSM elimina leituras caras.** Muitas tabelas sem compactação
  aumentam a latência de leitura e o espaço em disco. Compactar é parte do
  projeto, não detalhe opcional.

## Resumo

LSM troca atualização no lugar por escrita sequencial e tabelas imutáveis.
Memtable recebe escritas, flush gera SSTable com blocos e índice esparso,
tombstone apaga de forma lógica e compactação junta versões. A busca olha
da versão mais nova para a mais antiga e para no primeiro valor ou tombstone.
O custo de escrita é baixo; o de leitura depende de quantas tabelas existem,
e é por isso que a compactação precisa acontecer.

<LessonComplete
    moduleId="rust-advanced-module-5"
    lessonId="4-indice-lsm"
/>
