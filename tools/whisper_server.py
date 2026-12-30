"""Loopback-only Chinese WAV transcription for SayHand on Apple silicon."""

import io
import json
import os
import secrets
import wave
from email import policy
from email.parser import BytesParser
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

os.environ["HF_HUB_OFFLINE"] = "1"
import mlx_whisper
import numpy as np

ROOT = Path(__file__).resolve().parent
MODEL = ROOT / "model"
ALIAS = "whisper-1"
RATE = 16000
MAX_BYTES = 8_000_000


def decode(samples):
    result = mlx_whisper.transcribe(
        samples, path_or_hf_repo=str(MODEL), language="zh", temperature=0.0,
        initial_prompt="简体中文。微信、访达、记事本、备忘录、浏览器、日历、邮件。", verbose=None, condition_on_previous_text=False,
    )
    return result["text"].strip()


def read_form(content_type, data):
    if not content_type.lower().startswith("multipart/form-data;") or any(
        c in content_type for c in "\r\n"
    ):
        raise ValueError
    header = f"Content-Type: {content_type}\r\n\r\n".encode("ascii")
    msg = BytesParser(policy=policy.default).parsebytes(header + data)
    if not msg.is_multipart() or msg.defects:
        raise ValueError
    fields = {}
    for part in msg.iter_parts():
        name = part.get_param("name", header="Content-Disposition")
        if not name or name in fields or part.is_multipart():
            raise ValueError
        fields[name] = part.get_payload(decode=True)
    if fields.get("model") != ALIAS.encode() or not fields.get("file"):
        raise ValueError
    with wave.open(io.BytesIO(fields["file"])) as wav:
        if (wav.getframerate(), wav.getnchannels(), wav.getsampwidth()) != (RATE, 1, 2):
            raise ValueError
        frames = wav.getnframes()
        if not 0 < frames <= MAX_BYTES // 2:
            raise ValueError
        audio = wav.readframes(frames)
        if len(audio) != frames * 2:
            raise ValueError
    return np.frombuffer(audio, dtype="<i2").astype(np.float32) / 32768


class Handler(BaseHTTPRequestHandler):
    timeout = 10

    def log_message(self, *args):
        pass  # Never log request contents or transcripts.

    def reply(self, status, payload):
        data = json.dumps(payload, ensure_ascii=False).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def error(self, status, reason):
        self.reply(status, {"error": {"message": reason, "type": "transcription_error"}})

    def do_GET(self):
        if self.path == "/health":
            return self.reply(200, {"status": "ready"})
        self.error(404, "Unknown endpoint")

    def do_POST(self):
        if self.path != "/v1/audio/transcriptions":
            return self.error(404, "Unknown endpoint")
        if not secrets.compare_digest(self.headers.get("Authorization", "").encode(), self.server.auth):
            return self.error(401, "Invalid API key")
        try:
            size = int(self.headers.get("Content-Length", "0"))
            if not 0 < size <= MAX_BYTES:
                return self.error(413, "Invalid audio size")
            data = self.rfile.read(size)
            if len(data) != size:
                raise ValueError
            audio = read_form(self.headers.get("Content-Type", ""), data)
        except Exception:
            return self.error(400, "Expected whisper-1 and a 16 kHz mono PCM16 WAV")
        try:
            silent = len(audio) < RATE // 10 or np.max(np.abs(audio)) < 0.003
            text = "" if silent else decode(audio)
        except Exception:
            return self.error(500, "Transcription failed")
        self.reply(200, {"text": text})


if __name__ == "__main__":
    key = (ROOT / "backend.key").read_bytes().strip()
    if len(key) < 32 or not (MODEL / "weights.npz").is_file():
        raise RuntimeError("Check backend.key and local MLX model files")
    decode(np.zeros(RATE, dtype=np.float32))  # Warm up once before accepting audio.
    # Serialize Metal inference to bound memory usage.
    with HTTPServer(("127.0.0.1", 18765), Handler) as server:
        server.auth = b"Bearer " + key
        server.serve_forever()
