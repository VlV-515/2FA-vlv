#!/usr/bin/env python3
"""Writes a vault with fictional accounts, for screenshots, manual tests and benchmarks.

Usage: fake-vault.py FOLDER [ACCOUNTS]
Run the app with TWOFA_DATA_DIR=FOLDER to use it without touching the real data.
"""

from __future__ import annotations

import base64
import hashlib
import json
import os
import sys
import uuid

SHOWN = [
    # issuer, name, kind, favorite, folder
    ("GitHub", "ana@example.com", "totp", True, None),
    ("Google", "ana.demo@example.com", "totp", True, None),
    ("Amazon Web Services", "team@example.com", "totp", False, "Work"),
    ("Slack", "ana@example.com", "totp", False, "Work"),
    ("Acme VPN", "a.rivera", "hotp", False, "Work"),
    ("Discord", "ana", "totp", False, None),
    ("Steam", "ana_plays", "steam", False, None),
    ("Dropbox", "ana@example.com", "totp", False, None),
    ("Reddit", "ana_reads", "totp", False, None),
]


def identifier(text: str) -> str:
    return str(uuid.uuid5(uuid.NAMESPACE_OID, text)).upper()


def record(index: int, issuer: str, name: str, kind: str, favorite: bool, folder: str | None) -> dict:
    secret = base64.b32encode(hashlib.sha1(f"fictional {index}".encode()).digest()).decode()
    account = {
        "id": identifier(f"account {index}"),
        "issuer": issuer,
        "name": name,
        "secret": "",
        "kind": kind,
        "algorithm": "SHA1",
        "digits": 5 if kind == "steam" else 6,
        "period": 30,
        "counter": 0,
        "isFavorite": favorite,
        "createdAt": 700000000 + index,
    }
    if folder:
        account["folderID"] = identifier(folder)
    return {"account": account, "inlineSecret": secret}


def main() -> None:
    folder = sys.argv[1]
    count = int(sys.argv[2]) if len(sys.argv) > 2 else len(SHOWN)
    accounts = [
        SHOWN[i] if i < len(SHOWN) else (f"Service {i}", f"user{i}@example.com", "totp", False, None)
        for i in range(count)
    ]
    vault = {
        "version": 1,
        "accounts": [record(i, *account) for i, account in enumerate(accounts)],
        "folders": [{"id": identifier("Work"), "name": "Work"}],
    }
    os.makedirs(folder, exist_ok=True)
    path = os.path.join(folder, "vault.json")
    with open(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w") as file:
        json.dump(vault, file, indent=2)
    print(path)


if __name__ == "__main__":
    main()
