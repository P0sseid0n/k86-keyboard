"""Cliente mínimo grpc-web para o iot_driver do Attack Shark (127.0.0.1:3814)."""
import sys, struct, http.client, json

sys.stdout.reconfigure(encoding="utf-8")
HOST, PORT = "127.0.0.1", 3814


def varint(n):
    out = b""
    while True:
        b = n & 0x7F
        n >>= 7
        if n:
            out += bytes([b | 0x80])
        else:
            return out + bytes([b])


def field_bytes(num, data):
    return varint(num << 3 | 2) + varint(len(data)) + data


def field_int(num, v):
    return varint(num << 3 | 0) + varint(v)


def parse(buf):
    """Decodifica protobuf genérico -> lista de (campo, valor)."""
    i, out = 0, []
    while i < len(buf):
        key = 0; shift = 0
        while True:
            b = buf[i]; i += 1
            key |= (b & 0x7F) << shift; shift += 7
            if not b & 0x80:
                break
        num, wt = key >> 3, key & 7
        if wt == 0:
            v = 0; shift = 0
            while True:
                b = buf[i]; i += 1
                v |= (b & 0x7F) << shift; shift += 7
                if not b & 0x80:
                    break
            out.append((num, v))
        elif wt == 2:
            ln = 0; shift = 0
            while True:
                b = buf[i]; i += 1
                ln |= (b & 0x7F) << shift; shift += 7
                if not b & 0x80:
                    break
            out.append((num, buf[i:i + ln])); i += ln
        elif wt == 5:
            out.append((num, buf[i:i + 4])); i += 4
        elif wt == 1:
            out.append((num, buf[i:i + 8])); i += 8
        else:
            raise ValueError(wt)
    return out


def call(method, payload=b"", stream=False, timeout=3):
    conn = http.client.HTTPConnection(HOST, PORT, timeout=timeout)
    body = b"\x00" + struct.pack(">I", len(payload)) + payload
    conn.request("POST", "/driver.DriverGrpc/" + method, body,
                 {"Content-Type": "application/grpc-web+proto", "X-Grpc-Web": "1", "Accept": "application/grpc-web+proto"})
    r = conn.getresponse()
    data = b""
    try:
        while True:
            chunk = r.read1(65536) if stream else r.read()
            if not chunk:
                break
            data += chunk
            if stream and len(data) > 5:
                ln = struct.unpack(">I", data[1:5])[0]
                if len(data) >= 5 + ln:
                    break
            if not stream:
                break
    except Exception as e:
        if not data:
            raise
    msgs = []
    i = 0
    while i + 5 <= len(data):
        flag = data[i]; ln = struct.unpack(">I", data[i + 1:i + 5])[0]
        part = data[i + 5:i + 5 + ln]
        msgs.append((flag, part)); i += 5 + ln
    return msgs


def devlist():
    msgs = call("watchDevList", stream=True)
    for flag, part in msgs:
        if flag & 0x80:
            continue
        for num, v in parse(part):
            if num == 1:
                print("DJDev:")
                for n2, v2 in parse(v):
                    if isinstance(v2, bytes):
                        try:
                            sub = parse(v2)
                            print("  ", n2, sub)
                        except Exception:
                            print("  ", n2, v2)
                    else:
                        print("  ", n2, v2)
            else:
                print("campo", num, v)


def paths():
    """Retorna os caminhos HID que o iot_driver conhece (texto exato)."""
    res = []
    for flag, part in call("watchDevList", stream=True):
        if flag & 0x80:
            continue
        for num, v in parse(part):
            for n2, v2 in parse(v):
                if isinstance(v2, bytes):
                    for n3, v3 in parse(v2):
                        if n3 == 3:
                            res.append(v3.decode())
    return res


def pick(sel):
    for p in paths():
        if sel.lower() in p.lower():
            return p
    raise SystemExit("caminho não encontrado: " + sel)


def send(path, msg, checksum=1):
    p = field_bytes(1, path.encode()) + field_bytes(2, bytes(msg)) + field_int(3, checksum)
    return call("sendMsg", p)


def read(path):
    p = field_bytes(1, path.encode())
    return call("readMsg", p)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "list":
        devlist()
    elif cmd == "get":  # get <path>
        path = pick(sys.argv[2])
        m = [0] * 64; m[0] = 135
        print("send", send(path, m))
        for f, part in read(path):
            if f & 0x80:
                print("trailer", part); continue
            for n, v in parse(part):
                print(n, v.hex(" ") if isinstance(v, bytes) else v)
    elif cmd == "set":  # set <path> mode speed bright option r g b
        path = pick(sys.argv[2])
        vals = [int(x) for x in sys.argv[3:]]
        m = [0] * 64; m[0] = 7
        for k, v in enumerate(vals):
            m[1 + k] = v
        print("send", send(path, m))
