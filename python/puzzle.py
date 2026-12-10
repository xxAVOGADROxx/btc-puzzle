#!/usr/bin/env python3
"""
Bitcoin puzzle de juguete: secp256k1 + direcciones desde cero, sin librerías.

  python3 puzzle.py addr <k_hex>            -> dirección de la clave privada k
  python3 puzzle.py solve <n> <dirección>   -> fuerza bruta en [2^(n-1), 2^n)
  python3 puzzle.py bench <n_min> <n_max>   -> puzzles propios, mide escalado O(2^n)
  python3 puzzle.py bsgs <n>                -> puzzle con pubkey expuesta, O(2^(n/2))
"""
import hashlib, math, secrets, sys, time

# --- La curva secp256k1:  y^2 = x^3 + 7  (mod p) -------------------------
p = 2**256 - 2**32 - 977                      # primo del cuerpo
N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141  # orden del grupo
G = (0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798,
     0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8)
O = None                                       # punto en el infinito (el "0" del grupo)

def add(P, Q):
    """Suma de puntos: la recta por P y Q corta la curva en un 3er punto; se refleja."""
    if P is O: return Q
    if Q is O: return P
    (x1, y1), (x2, y2) = P, Q
    if x1 == x2 and (y1 + y2) % p == 0: return O
    if P == Q: m = 3 * x1 * x1 * pow(2 * y1, -1, p)      # tangente
    else:      m = (y2 - y1) * pow(x2 - x1, -1, p)       # secante
    x3 = (m * m - x1 - x2) % p
    return (x3, (m * (x1 - x3) - y1) % p)

def mul(k, P=G):
    """k·P por doblar-y-sumar: O(log k) sumas. Esto es la 'exponenciación' de ECC."""
    R = O
    while k:
        if k & 1: R = add(R, P)
        P = add(P, P); k >>= 1
    return R

def neg(P): return O if P is O else (P[0], (-P[1]) % p)

# --- De clave pública a dirección Bitcoin ---------------------------------
def compressed(P):  return (b'\x02' if P[1] % 2 == 0 else b'\x03') + P[0].to_bytes(32, 'big')
def hash160(b):     return hashlib.new('ripemd160', hashlib.sha256(b).digest()).digest()

B58 = '123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz'
def b58check(payload):
    raw = payload + hashlib.sha256(hashlib.sha256(payload).digest()).digest()[:4]
    n, s = int.from_bytes(raw, 'big'), ''
    while n: n, r = divmod(n, 58); s = B58[r] + s
    return '1' * (len(raw) - len(raw.lstrip(b'\0'))) + s
def b58decode(s):
    n = 0
    for c in s: n = n * 58 + B58.index(c)
    raw = n.to_bytes(25, 'big')
    assert hashlib.sha256(hashlib.sha256(raw[:21]).digest()).digest()[:4] == raw[21:], 'checksum'
    return raw[1:21]

def address(P): return b58check(b'\x00' + hash160(compressed(P)))

# --- Ataque 1: fuerza bruta (sólo conocemos la dirección) -----------------
def brute(n, target_h160, verbose=True):
    lo, hi = 2**(n - 1), 2**n
    P, t0 = mul(lo), time.perf_counter()
    for k in range(lo, hi):                    # k·G -> (k+1)·G con UNA suma, no un mul
        if hash160(compressed(P)) == target_h160:
            dt = time.perf_counter() - t0
            if verbose: print(f'  ¡encontrada! k = {hex(k)}  ({k - lo + 1:,} claves en {dt:.2f}s, {(k-lo+1)/dt:,.0f} claves/s)')
            return k, k - lo + 1, dt
        P = add(P, G)
    return None, hi - lo, time.perf_counter() - t0

# --- Ataque 2: baby-step giant-step (conocemos la clave PÚBLICA) ----------
def bsgs(n, Q):
    """Busca k en [2^(n-1), 2^n) con k·G = Q.  k = lo + i·m + j,  0 <= j < m."""
    lo, width = 2**(n - 1), 2**(n - 1)
    m = math.isqrt(width) + 1
    t0 = time.perf_counter()
    baby, P = {}, O                            # tabla j·G -> j   (m entradas)
    for j in range(m):
        baby[P[0] if P else None] = j; P = add(P, G)
    step = neg(mul(m))                         # -m·G
    R = add(Q, neg(mul(lo)))                   # Q - lo·G = (i·m + j)·G
    for i in range(m + 1):                     # giant steps: restar m·G cada vez
        j = baby.get(R[0] if R else None)
        if j is not None:
            for k in (lo + i * m + j, lo + i * m - j):   # x igual -> ±j
                if lo <= k < 2**n and mul(k) == Q:
                    return k, m + i, time.perf_counter() - t0
        R = add(R, step)
    return None, 2 * m, time.perf_counter() - t0

if __name__ == '__main__':
    cmd = sys.argv[1]
    if cmd == 'addr':
        print(address(mul(int(sys.argv[2], 16))))
    elif cmd == 'solve':
        n, a = int(sys.argv[2]), sys.argv[3]
        print(f'puzzle #{n}: buscando en [2^{n-1}, 2^{n}) = {2**(n-1):,} claves')
        brute(n, b58decode(a))
    elif cmd == 'bench':
        for n in range(int(sys.argv[2]), int(sys.argv[3]) + 1):
            k = 2**(n - 1) + secrets.randbelow(2**(n - 1))       # puzzle nuevo, secreto
            _, tried, dt = brute(n, hash160(compressed(mul(k))), verbose=False)
            print(f'  n={n:2d}  espacio={2**(n-1):>12,}  probadas={tried:>12,}  {dt:7.2f}s')
    elif cmd == 'bsgs':
        n = int(sys.argv[2])
        k = 2**(n - 1) + secrets.randbelow(2**(n - 1))
        Q = mul(k)
        print(f'puzzle #{n} con pubkey expuesta; espacio = {2**(n-1):,} claves')
        found, ops, dt = bsgs(n, Q)
        print(f'  ¡encontrada! k = {hex(found)}  (correcta: {found == k})  '
              f'{ops:,} sumas de puntos en {dt:.2f}s  (fuerza bruta necesitaría ~{2**(n-2):,})')
