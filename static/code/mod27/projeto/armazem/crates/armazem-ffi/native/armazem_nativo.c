/* Biblioteca C local do `armazem`: CRC32C e compressão RLE simples.
 *
 * O código Rust só chama estas funções através de `armazem-ffi`, que valida
 * tamanhos, aloca os buffers e transforma códigos de erro em `Result`.
 */
#include <stddef.h>
#include <stdint.h>

static const uint32_t POLINOMIO_CRC32C = 0x82F63B78u;

uint32_t armazem_crc32c(const uint8_t *dados, size_t tamanho) {
    uint32_t crc = 0xFFFFFFFFu;
    for (size_t i = 0; i < tamanho; i++) {
        crc ^= (uint32_t)dados[i];
        for (int bit = 0; bit < 8; bit++) {
            if (crc & 1u) {
                crc = (crc >> 1) ^ POLINOMIO_CRC32C;
            } else {
                crc >>= 1;
            }
        }
    }
    return ~crc;
}

/* Pior caso da compressão: cada bloco literal de 128 bytes ganha 1 byte de
 * controle. A função não escreve além de `cap_saida`. */
static int emitir_controle(uint8_t *saida, size_t cap_saida, size_t *pos,
                           uint8_t controle) {
    if (*pos >= cap_saida) {
        return -1;
    }
    saida[*pos] = controle;
    *pos += 1;
    return 0;
}

long armazem_rle_comprimir(const uint8_t *entrada, size_t tam_entrada,
                           uint8_t *saida, size_t cap_saida) {
    size_t i = 0;
    size_t pos = 0;

    while (i < tam_entrada) {
        size_t corrida = 1;
        while (i + corrida < tam_entrada && corrida < 128 &&
               entrada[i + corrida] == entrada[i]) {
            corrida++;
        }

        if (corrida >= 3) {
            if (emitir_controle(saida, cap_saida, &pos,
                                (uint8_t)(0x80u | (corrida - 1))) != 0 ||
                pos >= cap_saida) {
                return -1;
            }
            saida[pos++] = entrada[i];
            i += corrida;
            continue;
        }

        /* Bloco literal: para antes de uma corrida de 3 ou de 128 bytes. */
        size_t inicio = i;
        size_t literal = 0;
        while (i < tam_entrada && literal < 128) {
            if (i + 2 < tam_entrada && entrada[i] == entrada[i + 1] &&
                entrada[i] == entrada[i + 2]) {
                break;
            }
            i++;
            literal++;
        }
        if (literal == 0) {
            /* Não deveria acontecer: a corrida >= 3 foi tratada acima. */
            return -1;
        }
        if (emitir_controle(saida, cap_saida, &pos,
                            (uint8_t)(literal - 1)) != 0) {
            return -1;
        }
        if (pos + literal > cap_saida) {
            return -1;
        }
        for (size_t j = 0; j < literal; j++) {
            saida[pos++] = entrada[inicio + j];
        }
    }
    return (long)pos;
}

long armazem_rle_descomprimir(const uint8_t *entrada, size_t tam_entrada,
                              uint8_t *saida, size_t cap_saida) {
    size_t i = 0;
    size_t pos = 0;

    while (i < tam_entrada) {
        uint8_t controle = entrada[i++];
        size_t quantidade = (size_t)(controle & 0x7Fu) + 1;

        if (controle & 0x80u) {
            if (i >= tam_entrada || pos + quantidade > cap_saida) {
                return -1;
            }
            uint8_t valor = entrada[i++];
            for (size_t j = 0; j < quantidade; j++) {
                saida[pos++] = valor;
            }
        } else {
            if (i + quantidade > tam_entrada || pos + quantidade > cap_saida) {
                return -1;
            }
            for (size_t j = 0; j < quantidade; j++) {
                saida[pos++] = entrada[i + j];
            }
            i += quantidade;
        }
    }
    return (long)pos;
}
