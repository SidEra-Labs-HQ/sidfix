+++
id = "node-eaddrinuse"
title = "Port already in use (EADDRINUSE)"
tools = ["node", "npm", "vite", "next"]
match = [
  'EADDRINUSE: address already in use (?:[\d.]*|::|\[::\]):?:?(?P<port>\d+)',
  'listen EADDRINUSE',
]
examples = [
  '''
node:events:497
      throw er; // Unhandled 'error' event
      ^

Error: listen EADDRINUSE: address already in use :::3000
    at Server.setupListenHandle [as _listen2] (node:net:1908:16)
''',
  'Error: listen EADDRINUSE: address already in use 127.0.0.1:5173',
]
+++

## What happened

Something else is already listening on port {port}, so your server can't start there. Usually it's an old copy of the same dev server that didn't shut down, often left running in another terminal tab.

## Fix

Find out what is holding the port:

```sh
# macOS / Linux
lsof -i :{port}
```

```powershell
# Windows
Get-NetTCPConnection -LocalPort {port} | Select-Object OwningProcess
```

Stop that process if it's yours (use the PID from above):

```sh
kill <PID>          # macOS / Linux
```

```powershell
Stop-Process -Id <PID>   # Windows
```

Or run your server on another port instead, for example `PORT=3001 npm run dev`.

## Why

Only one program can listen on a given port and address at a time. Node reports this as `EADDRINUSE` instead of picking a free port for you.
