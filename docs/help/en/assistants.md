---
section: using
order: 8
---

# Connect an AI assistant

An AI assistant, like Claude, can search your collection and answer questions about it: “Which books did I add this
year?” If you let it, it can also add and edit items.

**Assistants** is in the menu under the account button, at the top right. If you don’t see it, an administrator hasn’t
enabled assistants.

## Connect an assistant

1. Open **Assistants** and copy the address.
2. [Add Omnia to your assistant](#add-omnia-to-your-assistant), with this address.
3. The assistant opens Omnia in your browser. Sign in if Omnia asks you to.
4. Check the name of the assistant, your account and the site you go back to. If you didn’t start this yourself, select
   **Cancel**.
5. To let it write, check **Add and edit items**.
6. Select **Connect**.

An assistant on the Internet, like claude.ai, can only reach an Omnia that is on the Internet too, over HTTPS. An
assistant that runs on your computer, like Claude Code, can also use one on your own network.

If Omnia says **This assistant can’t connect**, follow the reason it gives. Omnia only accepts assistants that identify
themselves with a public document on the Internet, as Claude does; the others can’t connect.

## Add Omnia to your assistant

Replace `https://omnia.example.com/mcp` with the address you copied from **Assistants**.

### Claude (web, desktop and mobile)

Your Omnia must be on the Internet, over HTTPS, on port 443.

1. In [claude.ai](https://claude.ai/customize/connectors), open **Customize > Connectors**.
2. Select **Add**, then **Add custom connector**.
3. Paste the address, then select **Continue**.
4. Keep **OAuth** and **Claude’s OAuth client (CIMD)**.
5. Select **Add**, then **Connect**.

On a Team or Enterprise plan, an owner must first add the connector for the organization.

### Claude Code

```sh
claude mcp add --scope user --transport http omnia https://omnia.example.com/mcp
claude mcp login omnia
```

### Codex

You need version 0.148.0 or later.

```sh
codex mcp add omnia --url https://omnia.example.com/mcp
codex mcp login omnia
```

In the app or the extension, open **MCP servers > Add server > Streamable HTTP**. Paste the address, save, restart, then
select **Authenticate**.

### ChatGPT

Your Omnia must be on the Internet, over HTTPS.

1. Open [chatgpt.com/plugins](https://chatgpt.com/plugins).
2. Select **+**, then **Add custom MCP server**.
3. Paste the address in **Server URL** and choose **OAuth**.
4. Accept the warning, select **Create as a plugin**, then install it.
5. Once connected, in a chat, type `@` and choose Omnia.

### VS Code (GitHub Copilot)

1. In the Command Palette, run **MCP: Add Server**.
2. Choose **HTTP**, paste the address and name the server `omnia`.
3. Accept the connection when VS Code asks.

### Other assistants

Look for “remote MCP server” or “HTTP” in its settings. It must support **CIMD** (*Client ID Metadata Documents*).
Otherwise, it can’t connect to Omnia.

## What it can do

| | **Read only** | **Read and write** |
| --- | --- | --- |
| Search and open your items, and the entities everyone shares | Yes | Yes |
| Add items, with an image | No | Yes, with your approval |
| Edit your items, and add or replace their image | No | Yes, with your approval |
| Add an entity, like a missing author | No | Yes, with your approval |
| Delete anything, edit an entity, remove an image, or change a gallery or the links between items | No | No |
| See or change someone else’s items | No | No |

It follows the same rules as you, but it can’t [save a wrong ISBN or barcode](my-collection.md#fill-in-the-fields)
despite the error: only you can, in the form. An image has the [same formats](my-collection.md#add-an-image), up to 10
MB from a web address, or 8 MB as a file.

It doesn’t see the links between items. When a type has a required gallery, or a required link to another item, the
assistant can’t add anything to it: do it yourself, in Omnia. Nor can it edit an item where that property is still
empty. The same goes when a rule between properties requires a gallery that is empty.

## Approve what it writes

An assistant writes in two steps. First, it prepares its changes, which saves nothing, and gets a review like this one:

> **Add 1 author**
>
> - Dan Simmons
>
> **Add 2 books**
>
> - Dune, author Frank Herbert, year 1965, with an image
> - Hyperion, author Dan Simmons, year 1989 (new author: Dan Simmons)
>
> **Edit 1 book**
>
> - Neuromancer: year 1983 → 1984

It must show you all of it and wait for your answer. Read each line, then say yes, or say what to correct: it then
prepares another review. Once confirmed, Omnia saves exactly what the review says.

A review holds 50 changes at most, works once and lasts an hour. If something in it changes in the meantime, like one of
its items, an item type or the name of an author, the assistant has to prepare it again.

**Omnia can’t check that the assistant showed you the review.** It tells the assistant to, but only the assistant knows
whether it did. Many assistants also ask before they use a tool that writes: keep that question on for Omnia, and check
**Add and edit items** only for an assistant you trust.

What it changed shows in [the history of each item](my-collection.md#see-the-history-of-an-item), with **Through
Claude** under the change.

## Disconnect an assistant

In **Assistants**, select **Disconnect**, then confirm. The assistant loses access at once. What it added stays.

To change what an assistant may do, disconnect it, then connect it again.

An assistant is also disconnected when:

- you don’t use it for 90 days;
- the email address of your account changes;
- Omnia sees that its access may have been copied.

When an administrator disables assistants, they all lose access, and get it back if assistants are enabled again.
