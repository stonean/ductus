---
description: Renamed — /govern is now /ductus. Install it with one command.
---

# govern

`/govern` was renamed `/ductus`, and this command no longer sets anything up.
Change no file in this project. Tell the user to run this in a terminal at the
project root, then start a new agent session and run `/ductus` there:

```bash
curl --proto '=https' --tlsv1.2 -sSfL https://github.com/stonean/ductus/releases/latest/download/install.sh | sh
```
