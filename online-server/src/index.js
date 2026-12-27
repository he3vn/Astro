const NAME_RE = /^[A-Za-z0-9_]{2,16}$/;
//Oh wait i need to type the whole alphabet and numbers gng
const SEED_CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
const MAX_MSG = 4096;

function newSeed() {
  const bytes = crypto.getRandomValues(new Uint8Array(8));
  let out = "";
  for (let i = 0; i < 8; i++) out += SEED_CHARS[bytes[i] % SEED_CHARS.length];
  return out;
}

function clampInt(v, min, max, fallback) {
  const n = Number(v);
  if (!Number.isFinite(n)) return fallback;
  return Math.max(min, Math.min(max, Math.trunc(n)));
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname === "/ws") {
      if ((request.headers.get("Upgrade") || "").toLowerCase() !== "websocket") {
        return new Response("Connect with a WebSocket.", { status: 426 });
      }
      const id = env.LOBBY.idFromName("lobby");
      return env.LOBBY.get(id).fetch(request);
    }
    return new Response("Astro online server is running.", {
      headers: { "content-type": "text/plain" }
    });
  }
};

export class Lobby {
  constructor(ctx, env) {
    this.ctx = ctx;
    this.env = env;
  }

  async fetch(request) {
    if ((request.headers.get("Upgrade") || "").toLowerCase() !== "websocket") {
      return new Response("Expected a WebSocket upgrade.", { status: 426 });
    }
    const pair = new WebSocketPair();
    const [client, server] = Object.values(pair);
    this.ctx.acceptWebSocket(server);
    server.serializeAttachment({ name: null });
    this.ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair("ping", "pong"));
    return new Response(null, { status: 101, webSocket: client });
  }

  async loadState() {
    let s = await this.ctx.storage.get("state");
    if (!s || typeof s !== "object") s = {};
    if (!s.challenges || typeof s.challenges !== "object") s.challenges = {};
    if (!s.matches || typeof s.matches !== "object") s.matches = {};
    return s;
  }

  saveState(s) {
    return this.ctx.storage.put("state", s);
  }

  send(ws, obj) {
    try { ws.send(JSON.stringify(obj)); } catch (e) {}
  }

  wsFor(sockets, name) {
    for (const ws of sockets) {
      const a = ws.deserializeAttachment();
      if (a && a.name === name) return ws;
    }
    return null;
  }

  sendTo(sockets, name, obj) {
    const ws = this.wsFor(sockets, name);
    if (ws) this.send(ws, obj);
  }

  status(s, name) {
    for (const id in s.matches) {
      const m = s.matches[id];
      if (m && (m.a === name || m.b === name)) return "match";
    }
    for (const target in s.challenges) {
      if (s.challenges[target] === name) return "waiting";
    }
    if (s.challenges[name]) return "challenged";
    return "free";
  }

  listPlayers(s) {
    const players = [];
    for (const ws of this.ctx.getWebSockets()) {
      const a = ws.deserializeAttachment();
      if (a && a.name) players.push({ name: a.name, state: this.status(s, a.name) });
    }
    players.sort((a, b) => (a.name.toLowerCase() < b.name.toLowerCase() ? -1 : 1));
    return players;
  }

  async broadcast(s) {
    const text = JSON.stringify({ type: "players", players: this.listPlayers(s) });
    for (const ws of this.ctx.getWebSockets()) {
      try { ws.send(text); } catch (e) {}
    }
  }

  matchFor(s, name) {
    for (const id in s.matches) {
      const m = s.matches[id];
      if (m && (m.a === name || m.b === name)) return { id, m };
    }
    return null;
  }

  async removePlayer(s, name, sockets) {
    let changed = false;
    if (s.challenges[name]) {
      const challenger = s.challenges[name];
      delete s.challenges[name];
      this.sendTo(sockets, challenger, { type: "declined", by: name });
      changed = true;
    }
    for (const target in s.challenges) {
      if (s.challenges[target] === name) {
        delete s.challenges[target];
        this.sendTo(sockets, target, { type: "challenge_cancelled", from: name });
        changed = true;
      }
    }
    for (const id in s.matches) {
      const m = s.matches[id];
      if (!m || (m.a !== name && m.b !== name)) continue;
      const opp = m.a === name ? m.b : m.a;
      delete s.matches[id];
      this.sendTo(sockets, opp, {
        type: "match_end", matchId: id, result: "win",
        reason: "opponent_left", opponent: name, seed: m.seed
      });
      changed = true;
    }
    if (changed) {
      await this.saveState(s);
      await this.broadcast(s);
    }
  }

  async handleMessage(ws, raw) {
    if (typeof raw !== "string" || raw.length > MAX_MSG) return;
    let msg;
    try { msg = JSON.parse(raw); } catch (e) { return; }
    if (!msg || typeof msg.type !== "string") return;

    const att = ws.deserializeAttachment() || {};
    const me = att.name || null;
    const sockets = this.ctx.getWebSockets();
    const s = await this.loadState();
//This is the actions i can explain better so what this does  is when u click like the join/start idk what im gonna call its gonna check ur name if its js not taken
//You see the second block for that part so yh after it give u the list of players and ur match if u got a req already needa build the ui for this
    if (msg.type === "hello") {
      const name = String(msg.name || "").trim();
      if (!NAME_RE.test(name)) {
        this.send(ws, { type: "error", code: "bad_name", message: "Use 2 to 16 letters or numbers." });
        return;
      }
      const other = this.wsFor(sockets, name);
      if (other && other !== ws) {
        this.send(ws, { type: "error", code: "name_taken", message: "Gng the name is taken." });
        return;
      }
      if (me && me !== name) await this.removePlayer(s, me, sockets);
      ws.serializeAttachment({ name });
      const match = this.matchFor(s, name);
      let matchInfo = null;
      if (match) {
        const opp = match.m.a === name ? match.m.b : match.m.a;
        matchInfo = {
          id: match.id, seed: match.m.seed, opponent: opp,
          opponentProgress: match.m.progress[opp] || { ante: 1, round: 0 }
        };
      }
      const challengeFrom = s.challenges[name] || null;
      let waitingFor = null;
      for (const target in s.challenges) {
        if (s.challenges[target] === name) waitingFor = target;
      }
      this.send(ws, {
        type: "welcome", name, players: this.listPlayers(s),
        match: matchInfo, challengeFrom, waitingFor
      });
      await this.broadcast(s);
      return;
    }
//This is just to check if it is still here and js gives u a pong back u get it?ping pong....
    if (msg.type === "ping") {
      this.send(ws, { type: "pong" });
      return;
    }

    if (!me) {
      this.send(ws, { type: "error", code: "not_ready", message: "Send hello first." });
      return;
    }
//Yh so this is to ask or like propose a challenge and he has to be online(the first block of brackets), and also check if he is free to play or nah
    if (msg.type === "challenge") {
      const to = String(msg.to || "");
      if (!NAME_RE.test(to) || to === me) return;
      if (!this.wsFor(sockets, to)) {
        this.send(ws, { type: "error", code: "offline", message: to + " is offline." });
        return;
      }
      if (this.status(s, me) !== "free") {
        this.send(ws, { type: "error", code: "busy", message: "You are already busy." });
        return;
      }
      if (this.status(s, to) !== "free") {
        this.send(ws, { type: "error", code: "busy", message: to + " is busy." });
        return;
      }
      s.challenges[to] = me;
      await this.saveState(s);
      this.send(ws, { type: "waiting", to });
      this.sendTo(sockets, to, { type: "challenged", from: me });
      await this.broadcast(s);
      return;
    }
    //These are going to be like the stuff or actions a player can do did a while to take this is for accepting the request
    //accept makes the match, both players get the same seed so its fair
    if (msg.type === "accept") {
      const from = String(msg.from || "");
      if (s.challenges[me] !== from) {
        this.send(ws, { type: "error", code: "no_challenge", message: "That challenge is gone." });
        return;
      }
      delete s.challenges[me];
      if (!this.wsFor(sockets, from)) {
        await this.saveState(s);
        await this.broadcast(s);
        this.send(ws, { type: "error", code: "offline", message: from + " left." });
        return;
      }
      const id = crypto.randomUUID();
      const seed = newSeed();
      s.matches[id] = { id, seed, a: from, b: me, progress: {}, created: Date.now() };
      await this.saveState(s);
      this.sendTo(sockets, from, { type: "match_start", matchId: id, seed, opponent: me });
      this.send(ws, { type: "match_start", matchId: id, seed, opponent: from });
      await this.broadcast(s);
      return;
    }
    //If he declines why did i even code ts if u dont wanna play DONT CLICK ONLINE
    if (msg.type === "decline") {
      const from = String(msg.from || "");
      if (s.challenges[me] !== from) return;
      delete s.challenges[me];
      await this.saveState(s);
      this.sendTo(sockets, from, { type: "declined", by: me });
      await this.broadcast(s);
      return;
    }
    //You can also cancel the challenge if u dont wanna wait that guy is kinda mean tho so report him to me
    if (msg.type === "cancel") {
      let changed = false;
      for (const target in s.challenges) {
        if (s.challenges[target] === me) {
          delete s.challenges[target];
          this.sendTo(sockets, target, { type: "challenge_cancelled", from: me });
          changed = true;
        }
      }
      if (changed) {
        await this.saveState(s);
        await this.broadcast(s);
      }
      return;
    }
//This is the main thing for game it js knows what round and ante. u on and shows it to ur challenger(gojo vs sukuna)
    if (msg.type === "progress") {
      const id = String(msg.matchId || "");
      const m = s.matches[id];
      if (!m || (m.a !== me && m.b !== me)) return;
      const opp = m.a === me ? m.b : m.a;
      const p = { ante: clampInt(msg.ante, 1, 99, 1), round: clampInt(msg.round, 0, 99, 0) };
      m.progress[me] = p;
      await this.saveState(s);
      this.sendTo(sockets, opp, { type: "opponent_progress", matchId: id, ante: p.ante, round: p.round });
      return;
    }
//Yh js ends the match it will be when soemone leses first
    if (msg.type === "finished") {
      const id = String(msg.matchId || "");
      const m = s.matches[id];
      if (!m || (m.a !== me && m.b !== me)) return;
      const opp = m.a === me ? m.b : m.a;
      const won = msg.won === true;
      delete s.matches[id];
      await this.saveState(s);
      this.send(ws, {
        type: "match_end", matchId: id,
        result: won ? "win" : "lose",
        reason: won ? "finish" : "out",
        opponent: opp, seed: m.seed
      });
      this.sendTo(sockets, opp, {
        type: "match_end", matchId: id,
        result: won ? "lose" : "win",
        reason: won ? "opponent_finish" : "opponent_out",
        opponent: me, seed: m.seed
      });
      await this.broadcast(s);
      return;
    }
  }

  async webSocketMessage(ws, message) {
    try {
      if (typeof message !== "string") return;
      await this.handleMessage(ws, message);
    } catch (e) {
      this.send(ws, { type: "error", code: "server_error", message: "Server error." });
    }
  }

  async dropPlayer(ws) {
    const att = ws.deserializeAttachment() || {};
    const name = att.name || null;
    if (!name) return;
    ws.serializeAttachment({ name: null });
    const s = await this.loadState();
    await this.removePlayer(s, name, this.ctx.getWebSockets());
  }

  async webSocketClose(ws) {
    try { ws.close(); } catch (e) {}
    await this.dropPlayer(ws);
  }

  async webSocketError(ws) {
    await this.dropPlayer(ws);
  }
}