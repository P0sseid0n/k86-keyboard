"""Escuta anúncios BLE do K86 (só escuta; não conecta nem pareia). Uso: ble_scan.py segundos arquivo [prefixo]
Registra endereço, nome, RSSI, serviços e dados do fabricante de qualquer anúncio com 'K86' no nome
ou cujo endereço comece pelo prefixo opcional (ex.: os 4 primeiros bytes do canal 1 do seu teclado,
para pegar também os anúncios sem nome)."""
import asyncio, sys, time
from bleak import BleakScanner
dur, arq = float(sys.argv[1]), sys.argv[2]
prefixo = sys.argv[3].upper() if len(sys.argv) > 3 else None
out = open(arq, 'w', encoding='utf-8'); t0 = time.time(); ult = {}
def cb(dev, adv):
    nome = adv.local_name or dev.name or ''
    end = dev.address.upper()
    if 'K86' not in nome.upper() and not (prefixo and end.startswith(prefixo)): return
    chave = (end, nome); agora = time.time()
    if agora - ult.get(chave, 0) < 1.0: return
    ult[chave] = agora
    linha = '%7.2f  %s  nome=%r  rssi=%s  servicos=%s  fab=%s' % (agora - t0, end, nome, adv.rssi,
            list(adv.service_uuids), {k: v.hex() for k, v in adv.manufacturer_data.items()})
    out.write(linha + '\n'); out.flush(); print(linha, flush=True)
async def main():
    async with BleakScanner(detection_callback=cb, scanning_mode='active'):
        await asyncio.sleep(dur)
    out.write('FIM\n'); out.close()
asyncio.run(main())
