---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 05

O `armazem` agora sobrevive a quedas. Você ligou o `fsync` ao caminho de
escrita, desenhou um registro de WAL com checksum, separou snapshot de log,
implementou uma leitura tolerante a cauda truncada e testou falhas em pontos
determinísticos. O estado que antes vivia só em memória passou a ter uma
fonte durável e um procedimento de recuperação.

## O que você aprendeu

- **`write` não é durabilidade.** `write_all` entrega bytes ao kernel;
  `sync_data` e `sync_all` esperam o dispositivo. O snapshot usa `sync_all` e
  sincroniza o diretório depois do `rename`.
- **A ordem é log, memória, resposta.** Se a resposta sai antes do `fsync`,
  uma queda transforma uma confirmação em dado perdido. A política de `fsync`
  (`sempre`, `lote`, `nunca`) torna a troca explícita.
- **Registro de WAL é autocontido.** Cabeçalho de 20 bytes com LSN, tipo,
  flags, reservado, tamanho e CRC32C; payload com chave e valor prefixados
  por tamanho. O leitor valida tamanho, CRC e ordem de LSN antes de aplicar.
- **Cauda truncada não é o mesmo que corrupção.** Falta de bytes no último
  registro pode ser queda durante o `write` e é descartada. CRC errado com
  bytes completos ou truncamento no meio do log é corrupção e falha.
- **Snapshot é uma fronteira de LSN.** Carregue o snapshot e reproduza só
  registros com LSN maior. Replay idempotente permite descartar segmentos
  cobertos sem pressa e sobrevive a queda entre o snapshot e o descarte.
- **LSM adia organização.** Memtable, SSTable, índice esparso, tombstone e
  compactação trocam atualização no lugar por escrita sequencial. A ordem de
  busca e o descarte de tombstones são parte do contrato.
- **Teste de crash se injeta.** Cache e disco persistido separados, falha por
  contador, corte em todos os bytes da cauda e corrupção de byte no meio
  verificam o comportamento sem `sleep` nem processo morto.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. O cliente recebeu <code>ok</code> para um <code>put</code>. O processo caiu imediatamente depois. Por que o dado pode sumir?</summary>

Porque o `write_all` pode ter retornado com os bytes apenas no page cache do
sistema operacional. Se o servidor respondeu antes do `fsync`, a queda de
energia pode perder o registro. Uma escrita confirmada com durabilidade precisa
ter passado pelo `fsync` antes da resposta.

</details>

<details>
<summary>2. Por que o leitor do WAL rejeita o registro quando o CRC não bate, em vez de só ignorar o registro?</summary>

Um registro completo com CRC errado indica alteração no arquivo, não queda no
meio da escrita. Ignorá-lo e continuar aplicando registros seguintes poderia
produzir um estado diferente do real. O erro para a abertura e aponta offset e
motivo para diagnóstico.

</details>

<details>
<summary>3. Como o replay continua correto se a máquina caiu depois do snapshot e antes de apagar os segmentos antigos?</summary>

O snapshot guarda o último LSN que cobre. Na abertura, registros com LSN menor
ou igual a esse valor são ignorados. Os segmentos antigos ainda presentes são
reproduzidos sem efeito, e os registros novos depois do snapshot são
aplicados. O descarte pode ser repetido na próxima oportunidade.

</details>

<details>
<summary>4. Por que um tombstone não pode ser removido na primeira compactação?</summary>

Porque ainda pode existir uma SSTable mais antiga com valor para a mesma
chave. Se o tombstone sumir, a busca encontraria essa versão antiga e
ressuscitaria o dado apagado. O tombstone só pode ser descartado quando não há
mais tabela abaixo que possa conter a chave.

</details>

<details>
<summary>5. Por que o snapshot usa <code>rename</code> em vez de abrir o arquivo final e truncar?</summary>

Abrir o arquivo final para reescrever destrói o snapshot anterior antes de o
novo estar completo. Uma queda no meio deixa os dois estados inválidos.
Escrever em temporário, chamar `sync_all`, renomear e sincronizar o diretório
garante que o leitor veja o snapshot antigo ou o novo, nunca uma mistura.

</details>

<details>
<summary>6. Qual a diferença entre testar com <code>kill -9</code> e usar um disco simulado?</summary>

O processo morto testa sinais e limpeza, mas o page cache do sistema
operacional continua vivo, então escritas sem `fsync` ainda aparecem na
reabertura. O disco simulado com cache separado de persistido testa exatamente
o contrato de durabilidade e permite injetar falha em uma chamada específica de
forma determinística.

</details>

<details>
<summary>7. Por que o `armazem-wal` não depende do runtime nem do servidor?</summary>

Porque o formato do log é uma regra de dados, independente de transporte e de
agendamento. A mesma crate pode ser usada pelo servidor, pela CLI e pelos
testes. Essa separação facilita testar corte de bytes, CRC e LSN sem socket,
sem timer e sem thread.

</details>

<ModuleCertificate
    moduleId="rust-advanced-module-5"
    moduleName="Módulo 05: Persistência de baixo nível"
/>

## O que vem depois

O Módulo 06 trata de `unsafe`, memória e FFI: `MaybeUninit`, `ManuallyDrop`,
layout com `repr(C)`, encapsulamento de `unsafe`, chamada a código C e `mmap`.
O WAL e o snapshot construídos aqui são o terreno onde `mmap` e wrappers
seguros farão sentido.
