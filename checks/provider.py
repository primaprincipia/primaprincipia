"""A stand-in for GitHub and Google, where anyone can be anyone."""

import base64
import hashlib
import json
import threading
import zlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qsl, urlencode, urlsplit

PAGE = """<!DOCTYPE html><title>Provider</title><form action="agree">{}
<label>Name <input name="who"></label><button>Agree</button>
<button name="cancel" value="1">Cancel</button></form>"""


class Provider(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def answer(self, body, kind="application/json", status=200, **headers):
        body = (body if isinstance(body, str) else json.dumps(body)).encode()
        self.send_response(status)
        for name, value in {"Content-Type": kind, "Content-Length": len(body), **headers}.items():
            self.send_header(name, str(value))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        url = urlsplit(self.path)
        query = dict(parse_qsl(url.query))
        provider, _, page = url.path.strip("/").partition("/")
        if page == "authorize":
            keep = ("redirect_uri", "state", "code_challenge")
            fields = "".join(f'<input type="hidden" name="{k}" value="{query[k]}">' for k in keep)
            return self.answer(PAGE.format(fields), "text/html; charset=utf-8")
        if page == "agree":
            if "cancel" in query:
                result = {"error": "access_denied"}
            else:
                result = {"code": f"{query['who']} {query['code_challenge']}"}
            to = f"{query['redirect_uri']}?{urlencode(result | {'state': query['state']})}"
            return self.answer("", status=302, Location=to)
        if not page:
            return self.answer("", status=204)  # The icon

        who = self.headers["Authorization"].removeprefix("Bearer ")
        number, email = zlib.crc32(who.encode()), f"{who.lower()}@example.org"
        if page == "user/emails":
            return self.answer([{"email": email, "primary": True, "verified": True}])
        if provider == "github":
            return self.answer({"id": number, "login": who.lower(), "name": who})
        self.answer({"sub": str(number), "name": who, "email": email, "email_verified": True})

    def do_POST(self):
        body = self.rfile.read(int(self.headers["Content-Length"])).decode()
        form = dict(parse_qsl(body))
        who, challenge = form["code"].rsplit(" ", 1)
        proof = hashlib.sha256(form["code_verifier"].encode()).digest()
        if base64.urlsafe_b64encode(proof).decode().rstrip("=") != challenge:
            return self.answer({"error": "bad_verification_code"})
        self.answer({"access_token": who})


def serve():
    """Runs until the end of the checks, and returns its address."""
    server = ThreadingHTTPServer(("127.0.0.1", 0), Provider)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f"http://127.0.0.1:{server.server_port}"
