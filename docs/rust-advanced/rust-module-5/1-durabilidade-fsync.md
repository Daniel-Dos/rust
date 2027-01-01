---
sidebar_position: 1
sidebar_label: 1. Durabilidade e fsync
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Durabilidade e `fsync`

## Objetivo

- separar o que `write` garante do que `fsync` garante;
- entender o caminho de uma escrita até o dispositivo e onde uma queda pode
  interrompê-la;
- usar `sync_data` e `sync_all` com critério;
- trocar um arquivo de forma atômica com `rename` e sincronizar o diretório.

## O que "gravado" significa

<LessonFigure
    name="rapido"
    alt="Ferris em uma esteira rolante levando registros de um buffer para um disco, representando o caminho entre write e fsync e o custo de esperar o dispositivo."
    caption="O write entrega bytes ao kernel; o fsync espera o dispositivo. A política de sincronização decide quanto vale essa espera."
    size="small"
    align="right"
/>

Em Rust, `File::write_all` chama o sistema operacional até todos os bytes
serem aceitos pelo kernel. Ao retornar `Ok(())`, os bytes estão no page cache
do sistema operacional, não necessariamente no dispositivo. O kernel pode
agrupar, reordenar e atrasar a gravação física. Uma queda de energia ou um
reset de máquina antes dessa gravação apaga a escrita, mesmo que o programa
tenha recebido `Ok`.

`File::sync_data` (no Unix, `fdatasync`) só retorna depois que o conteúdo do
arquivo chega ao armazenamento, ou depois que o dispositivo informa que
consegue garantir isso (por exemplo, com cache de escrita com bateria).
`File::sync_all` faz o mesmo incluindo metadados como tamanho e datas de
modificação.

O caminho completo tem quatro paradas:

```mermaid
flowchart LR
    accTitle: Caminho de uma escrita no disco
    accDescr: A aplicação escreve em um buffer em memória, o write copia para o page cache do sistema operacional, o fsync força a ida ao cache do dispositivo e o dispositivo grava na mídia. Uma queda entre write e fsync pode perder os dados; depois do fsync eles precisam sobreviver.
    App["Aplicação<br/>buffer em memória"] -->|"write_all"| Page["Page cache<br/>do sistema operacional"]
    Page -->|"sync_data"| Dev["Cache do dispositivo"]
    Dev -->|"gravação física"| Midia[(Mídia)]
    Page -.->|"queda aqui perde<br/>o que só está no cache"| Perda["Dado perdido"]
    Dev -.->|"queda aqui depende<br/>do cache do disco"| Perda
```

Por que o `fsync` é caro? Porque espera uma resposta do hardware. Fazer
`fsync` a cada registro de um WAL é simples de raciocinar, mas limita a taxa
de escrita à latência do dispositivo. Agrupar vários registros e sincronizar
uma vez ("group commit") amortiza o custo, ao preço de uma janela maior em
que registros confirmados só em memória podem sumir. O banco SQLite expõe
essa troca com `PRAGMA synchronous`: em `FULL`, cada commit sincroniza o WAL;
em `NORMAL`, o commit costuma pular o `fsync` do WAL e a durabilidade fica
dependente do checkpoint.

## Escrita parcial e a ordem das chamadas

`write` pode aceitar menos bytes do que você passou. Por isso o código de
produção usa `write_all`. Mas `write_all` também pode falhar no meio: parte
dos bytes já foi para o arquivo e o retorno é `Err`. Quem lê o arquivo depois
não deve tratar esse resto como um registro inteiro. É por isso que o WAL da
Aula 2 tem checksum e a leitura distingue cauda truncada de fim normal.

Em um mesmo arquivo, `sync_data` não ordena escritas feitas por descritores
diferentes nem garante que um `rename` esteja visível. Para gravar um
snapshot:

1. escreva o conteúdo em um arquivo temporário no mesmo diretório;
2. chame `sync_all` no arquivo temporário;
3. renomeie o temporário para o nome final com `fs::rename`;
4. abra o diretório e chame `sync_all` nele, para persistir a troca do nome.

`rename` no mesmo sistema de arquivos substitui o destino de forma atômica:
quem abre depois vê o arquivo antigo ou o novo, nunca uma mistura. Se o
destino estivesse em outro ponto de montagem, `rename` falha; por isso o
temporário fica no mesmo diretório do snapshot.

## Exemplo executável

O exemplo grava quatro registros, sincroniza cada um, fecha, troca o
temporário pelo nome final, sincroniza o diretório e reabre o arquivo como se
o processo tivesse acabado de subir.

<InteractiveCodeSnippet
    src="code/mod23/durabilidade.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
arquivo: /tmp/armazem-durabilidade-147864/dados.wal
registros reabertos: 4
ultimo: lsn=4;chave=sku-4;valor=v4
temporario sumiu: true
```

O número do processo no caminho varia a cada execução. O que importa é a
ordem: o arquivo `dados.wal` só aparece completo depois do `rename`, e o
temporário não sobra.

## Erros comuns

- **Achar que `flush()` do `BufWriter` é durabilidade.** `flush` só esvazia
  o buffer do processo em direção ao kernel. O `fsync` ainda é necessário.
- **Ignorar o erro de `sync_data`.** Em um erro de I/O, o registro pode não
  ter chegado ao disco; responder `Ok` para o cliente depois disso cria uma
  confirmação falsa. Trate o erro como falha da operação.
- **Chamar `sync_all` em cada registro sem medir.** Funciona, mas o custo
  deixa de ser aceitável em carga real. Escolha a política de forma
  explícita: sempre, em lote ou nunca.
- **Esquecer o diretório.** Renomear sem sincronizar o diretório pode deixar
  o snapshot antigo após uma queda, dependendo do sistema de arquivos.
- **Confiar no `sync_data` como garantia universal.** Ele é uma instrução
  ao sistema operacional e ao dispositivo. Discos e controladores que violam
  o contrato de cache podem perder dados mesmo depois de um `fsync` bem
  sucedido; por isso existe checksum e verificação.

## Resumo

`write_all` entrega bytes ao kernel; `sync_data` e `sync_all` pedem que
cheguem ao dispositivo. `sync_all` também cobre metadados e é usado no
snapshot e no diretório; `sync_data` basta para o conteúdo do WAL. A troca
atômica de arquivo é temporário, `sync_all`, `rename`, sincronizar o
diretório. A política de `fsync` é uma decisão de durabilidade e desempenho que
o `armazem` torna configurável.

<LessonComplete
    moduleId="rust-advanced-module-5"
    lessonId="1-durabilidade-fsync"
/>
