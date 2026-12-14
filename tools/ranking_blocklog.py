#!/usr/bin/env python3
"""Conta, a partir do BlockLog do painel (so leitura), blocos quebrados, mortes e abates de
jogador por nome, para preencher uma vez os contadores do /ranking (basics: blocks, deaths, kills).

    python3 tools/ranking_blocklog.py > /tmp/ranking.json

O BlockLog comecou em 10/12; o /ranking passa a contar sozinho depois do deploy do basics novo.
"""
import json
import struct
import sys
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import painel  # noqa: E402

RAIZ = "/plugins/data/blocklog"
REC = 28


def ler(caminho):
    # O painel limita as requisicoes (HTTP 429): espera e tenta de novo
    for espera in (0, 5, 15, 30, 60, 60):
        time.sleep(espera)
        try:
            return painel.api("GET", "/files/contents?file=" + painel.q(caminho), None, True)
        except SystemExit as e:
            if "429" not in str(e):
                raise
    raise SystemExit(f"{caminho}: painel recusando (429)")


def check(r):
    """O byte de conferencia do BlockLog: CRC-8 (0x07) comecando em 0xA5, sem o byte 19 e
    sem o bit de desfeito (rollback) do byte da acao."""
    c = 0xA5
    for i, x in enumerate(r):
        if i == 19:
            continue
        c ^= x & 0x7F if i == 18 else x
        for _ in range(8):
            c = ((c << 1) ^ 0x07) & 0xFF if c & 0x80 else (c << 1) & 0xFF
    return c


def quebras(dado, usuarios, conta):
    """Registros de bloco (28 bytes): user em 4..8, acao em 18 (0 = quebra), crc em 19."""
    for i in range(0, len(dado) - REC + 1, REC):
        r = dado[i:i + REC]
        if r[18] != 0 or check(r) != r[19]:  # so quebras (acao 0) nao desfeitas
            continue
        uid = struct.unpack_from("<I", r, 4)[0]
        nome = usuarios[uid] if uid < len(usuarios) else ""
        if nome and not nome.startswith("#"):
            conta[nome] += 1


def main():
    usuarios = ler(f"{RAIZ}/users.tbl").decode().splitlines()
    blocos, mortes, abates = Counter(), Counter(), Counter()
    arquivos = []
    for mundo in painel.arquivos(f"{RAIZ}/blocks"):
        for dia in painel.arquivos(f"{RAIZ}/blocks/{mundo}"):
            for f in painel.arquivos(f"{RAIZ}/blocks/{mundo}/{dia}"):
                if f.endswith(".c1"):
                    arquivos.append(f"{RAIZ}/blocks/{mundo}/{dia}/{f}")
    with ThreadPoolExecutor(2) as ex:
        for dado in ex.map(ler, arquivos):
            quebras(dado, usuarios, blocos)
    for f in painel.arquivos(f"{RAIZ}/events"):
        for linha in ler(f"{RAIZ}/events/{f}").decode(errors="replace").splitlines():
            c = linha.split("\t")
            if len(c) != 9 or c[1] != "kill" or not c[8].startswith("player:"):
                continue
            mortes[c[8][7:]] += 1
            if not c[2].startswith("#"):
                abates[c[2]] += 1
    nomes = sorted(set(blocos) | set(mortes) | set(abates), key=str.lower)
    json.dump({n: {"blocks": blocos[n], "deaths": mortes[n], "kills": abates[n]} for n in nomes}, sys.stdout, indent=1)
    print()


if __name__ == "__main__":
    main()
