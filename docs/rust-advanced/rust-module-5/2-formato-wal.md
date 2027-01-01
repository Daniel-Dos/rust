---
sidebar_position: 2
sidebar_label: 2. Formato do WAL
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Formato do WAL

## Objetivo

- projetar um registro append-only com LSN, tipo, tamanho, payload e checksum;
- calcular CRC32C e entender por que ele fica separado do payload;
- ler um log distinguindo fim normal, cauda truncada e corrupção no meio;
- rejeitar LSN fora de ordem e campos reservados preenchidos.

## Por que um log antes do estado

<LessonFigure
    name="quadro-negro"
    alt="Ferris apontando para um quadro-negro com o layout de um registro de WAL, mostrando cabeçalho, payload e checksum."
    caption="O formato do registro é um contrato fixo: LSN, tipo, tamanho, CRC32C e payload em posições conhecidas."
    size="small"
    align="right"
/>

O jeito mais simples de persistir um mapa seria reescrever o arquivo inteiro
a cada `put`. Funciona para poucas chaves e falha em escala: a escrita cresce
com o tamanho do banco e uma queda no meio da reescrita pode destruir dados
antigos. O WAL inverte a ordem. Cada operação vira um registro pequeno e
sequencial acrescentado ao fim de um arquivo; o estado atual pode ser
reconstruído aplicando os registros em ordem.

Append é amigável ao disco (escrita sequencial) e à recuperação: se a queda
interrompeu o último registro, os anteriores continuam íntegros. O preço é
que a leitura na inicialização percorre o log e que o arquivo cresce até
algum mecanismo de compactação, que a Aula 3 apresenta.

## Layout do registro

Cada registro tem 20 bytes de cabeçalho e um payload:

| Deslocamento | Campo | Tamanho | Descrição |
| --- | --- | --- | --- |
| 0 | `lsn` | 8 | número de sequência do log, `u64` crescente |
| 8 | `tipo` | 1 | `1` = `Put`, `2` = `Delete` |
| 9 | `flags` | 1 | reservado, deve ser `0` nesta versão |
| 10 | `reservado` | 2 | deve ser `0`; leitura rejeita outro valor |
| 12 | `tamanho` | 4 | bytes do payload, `u32` |
| 16 | `crc32c` | 4 | CRC32C dos primeiros 16 bytes do cabeçalho e do payload |
| 20 | `payload` | `tamanho` | campos da operação |

O payload usa o mesmo estilo de prefixo de tamanho do protocolo binário do
Módulo 04: primeiro `chave_len u16` e os bytes da chave; para `Put`, depois
`valor_len u32` e os bytes do valor. Chaves e valores são bytes arbitrários.
Todos os inteiros vão em big-endian, a mesma convenção das duas pontas do
protocolo.

```mermaid
flowchart LR
    accTitle: Layout de um registro de WAL
    accDescr: O registro começa com lsn de 8 bytes, tipo de 1 byte, flags de 1 byte, reservado de 2 bytes, tamanho de 4 bytes e crc32c de 4 bytes, seguido do payload com chave e valor. O checksum cobre os primeiros 16 bytes do cabeçalho mais o payload.
    Lsn["lsn<br/>8 bytes"] --> Tipo["tipo<br/>1 byte"]
    Tipo --> Flags["flags<br/>1 byte"]
    Flags --> Res["reservado<br/>2 bytes"]
    Res --> Tam["tamanho<br/>4 bytes"]
    Tam --> Crc["crc32c<br/>4 bytes"]
    Crc --> Pay["payload<br/>chave + valor"]
    Crc -. "coberto pelo CRC" .-> Cobertura["bytes 0..16 do cabeçalho + payload"]
    Pay -.-> Cobertura
```

O CRC não cobre a si mesmo, por isso fica no fim do cabeçalho. A leitura
recalcula sobre `cabecalho[..16]` e o payload e compara com o valor gravado.

### Por que CRC32C

CRC32C (Castagnoli) usa o polinômio refletido `0x82F63B78` e é o mesmo
algoritmo usado em redes e armazenamento modernos. O vetor de teste clássico
`"123456789"` produz `0xE3069283`. A implementação em tabela no exemplo tem
256 entradas e é gerada em tempo de compilação com `const fn`. Em código de
produção, uma crate como `crc32fast` evita dúvida sobre desempenho e
portabilidade; aqui o algoritmo aparece para deixar claro que o checksum é
computado sobre bytes exatos, não sobre uma estrutura em memória.

Um CRC detecta alterações acidentais (bit virando, byte faltando, pedaço
trocado), não é assinatura criptográfica. Um adversário que saiba recalcular
o CRC consegue forjar um registro. Integridade contra erro e integridade
contra fraude são requisitos diferentes.

## Lendo um log real

<InteractiveCodeSnippet
    src="code/mod23/wal_formato.rs"
    allowExecute={true}
    allowEdit={true} />

O programa gera um `Put` de `"sku-1"` = `"abc"`, um `Delete` da mesma chave,
lê os dois e depois mostra três falhas: corte no último registro, byte
alterado no payload do segundo registro e LSN repetido.

Saída:

```text
crc32c("123456789") = 0xE3069283
registro PUT: 34 bytes
registro DELETE: 27 bytes
WAL valido: 2 registros
corte no ultimo registro: CaudaTruncada { pendentes: 22 }
byte alterado no payload: Corrupcao { offset: 34, motivo: "checksum não bate" }
lsn repetido: LsnForaDeOrdem { lsn: 1, anterior: 1 }
```

Repare em três decisões do leitor:

1. **Tamanho acima do limite é corrupção imediata.** O cabeçalho de 20 bytes
   já traz `tamanho`; se ele passa de `MAX_PAYLOAD`, não faz sentido esperar
   esses bytes nem alocar o buffer. O erro aponta o offset do registro.
2. **Falta de bytes para completar o registro é cauda truncada.** Isso pode
   acontecer se o processo caiu no meio do `write_all`. O leitor ainda não
   viu o CRC, então não pode dizer que o registro vale.
3. **CRC errado com todos os bytes presentes é corrupção.** Não é um corte:
   o registro está completo, mas o conteúdo diverge do que foi gravado. Em um
   log real isso é tratado como erro duro, porque continuar depois de um
   registro corrompido pode aplicar operações fora de ordem.

`ler_tudo` do exemplo devolve `CaudaTruncada` para qualquer truncamento,
porque é uma leitura estrita. Na recuperação do banco, o comportamento é
diferente: a cauda truncada do último segmento é descartada e os registros
anteriores valem. Essa leitura tolerante fica na Aula 3.

## Erros comuns

- **Aceitar tamanho gigante antes de validar.** Sem limite, um byte trocado no
  campo `tamanho` vira alocação de gigabytes. O limite é parte do formato.
- **Calcular o CRC sobre a struct e não sobre os bytes.** O layout em memória
  muda entre compilações e versões do compilador. Checksum é sobre a
  representação serializada.
- **Confundir truncamento com corrupção.** Truncamento na cauda é esperado
  depois de uma queda entre `write` e `fsync`. Corrupção no meio do log nunca
  é esperada e não deve ser ignorada.
- **Não validar LSN.** Um `Delete` com LSN antigo ou repetido pode ser um
  bug de concorrência ou um log concatenado errado. O leitor exige que cada
  LSN seja estritamente maior que o anterior.
- **Deixar campos reservados passarem.** Um registro com `flags != 0` escrito
  por uma versão futura não pode ser interpretado por esta versão ignorando
  os bits. Rejeitar é mais seguro do que adivinhar.

## Resumo

O WAL é uma sequência de registros autocontidos. O cabeçalho de 20 bytes traz
LSN, tipo, campos reservados, tamanho e CRC32C; o payload leva chave e, no
`Put`, valor. O leitor valida limites e checksum antes de entregar o
registro, rejeita LSN fora de ordem e separa cauda incompleta de corrupção. O
formato é decidido uma vez e vira contrato: uma mudança incompatível pede
nova versão de arquivo ou nova marcação de registro.

<LessonComplete
    moduleId="rust-advanced-module-5"
    lessonId="2-formato-wal"
/>
