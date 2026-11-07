#!/usr/bin/env python3
import argparse
from pathlib import Path
import http.server
import socketserver

Handler = http.server.SimpleHTTPRequestHandler

def __main__():
    parser = argparse.ArgumentParser()
    parser.add_argument("repo")
    parser.add_argument("-p", "--port", type=int, default=6500)
    args = parser.parse_args()

    with socketserver.TCPServer(("", args.port), Handler) as httpd:
        print(f"Serving testing repo for {args.repo} on :{args.port}")
        httpd.serve_forever()

__main__()
