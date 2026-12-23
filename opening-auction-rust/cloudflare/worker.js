// Opening Auction — sala WebSocket en Cloudflare.
// Un único Durable Object mantiene las salas (código -> sockets) y las pools
// guardadas del servidor. La lógica del juego la ejecuta el cliente anfitrión
// (Jugador 1) con el motor oa-core compilado a WASM: este Worker solo enruta
// las acciones de juego al anfitrión y difunde sus snapshots a ambos.
function cleanName(value, fallback) {
  const name = String(value || "").trim().replace(/\s+/g, " ").slice(0, 20);
  return name || fallback;
}

export class RoomDO {
  constructor(ctx, env) {
    this.ctx = ctx;
    this.env = env;
    this.rooms = new Map();
    this.pools = {};
    this.loaded = false;
  }

  async load() {
    if (this.loaded) return;
    const stored = await this.ctx.storage.get("state");
    if (stored) {
      this.pools = stored.pools || {};
      this.rooms = new Map();
      for (const [code, v] of Object.entries(stored.rooms || {})) {
        this.rooms.set(code, {
          sockets: [null, null],
          lastSnapshot: v.lastSnapshot || null,
          hostName: v.hostName || "Jugador 1",
          guestName: v.guestName || "",
          started: !!v.started,
          createdAt: v.createdAt || 0,
        });
      }
    }
    this.refreshSockets();
    this.loaded = true;
  }

  // Tras despertar de hibernación, las salas recargadas de storage traen los
  // sockets a null; se reconstruyen desde los WebSockets vivos (attachment).
  refreshSockets() {
    try {
      for (const ws of this.ctx.getWebSockets()) {
        const att = ws.deserializeAttachment() || {};
        const room = att.room ? this.rooms.get(att.room) : undefined;
        if (room && (att.slot === 0 || att.slot === 1)) room.sockets[att.slot] = ws;
      }
    } catch {}
  }

  async persist() {
    const rooms = {};
    for (const [code, v] of this.rooms.entries()) {
      rooms[code] = {
        lastSnapshot: v.lastSnapshot,
        hostName: v.hostName || "",
        guestName: v.guestName || "",
        started: !!v.started,
        createdAt: v.createdAt || 0,
      };
    }
    await this.ctx.storage.put("state", { rooms, pools: this.pools });
  }

  async fetch(request) {
    await this.load();
    this.refreshSockets();
    const upgrade = (request.headers.get("Upgrade") || "").toLowerCase();
    if (upgrade !== "websocket") {
      const url = new URL(request.url);
      if (url.pathname === "/api/rooms") {
        const rooms = [];
        for (const [code, room] of this.rooms.entries()) {
          if (room.sockets[0] && !room.sockets[1] && !room.started && !room.lastSnapshot) {
            rooms.push({
              code,
              host: room.hostName || "Jugador 1",
              players: 1,
              capacity: 2,
              createdAt: room.createdAt || 0,
            });
          }
        }
        rooms.sort((a, b) => b.createdAt - a.createdAt);
        return new Response(JSON.stringify({ rooms }), {
          headers: {
            "content-type": "application/json; charset=utf-8",
            "cache-control": "no-store",
            "access-control-allow-origin": "*",
          },
        });
      }
      return new Response("RoomDO", { status: 404 });
    }
    const pair = new WebSocketPair();
    const client = pair[0];
    const server = pair[1];
    this.ctx.acceptWebSocket(server);
    return new Response(null, { status: 101, webSocket: client });
  }

  makeCode() {
    const alphabet = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let code = "";
    do {
      code = "";
      const bytes = new Uint8Array(6);
      crypto.getRandomValues(bytes);
      for (const b of bytes) code += alphabet[b % alphabet.length];
    } while (this.rooms.has(code));
    return code;
  }

  async webSocketMessage(ws, message) {
    await this.load();
    this.refreshSockets();
    let data;
    try {
      data = JSON.parse(message);
    } catch {
      return;
    }
    const att = ws.deserializeAttachment() || {};
    const attRoom = typeof att.room === "string" ? att.room : null;
    const attSlot = att.slot === 0 || att.slot === 1 ? att.slot : null;

    if (data.type === "host_snapshot") {
      if (attSlot !== 0 || !attRoom) return;
      const room = this.rooms.get(attRoom);
      if (!room || room.sockets[0] !== ws) return;
      if (!data.snapshot || typeof data.snapshot !== "object") return;
      room.lastSnapshot = data.snapshot;
      const text = JSON.stringify(data.snapshot);
      for (const s of room.sockets) {
        if (s) {
          try { s.send(text); } catch {}
        }
      }
      await this.persist();
      return;
    }

    if (data.type === "host_error") {
      if (attSlot !== 0 || !attRoom) return;
      const room = this.rooms.get(attRoom);
      if (!room || room.sockets[0] !== ws) return;
      const to = data.to;
      if (to !== 0 && to !== 1) return;
      try {
        room.sockets[to]?.send(JSON.stringify({ type: "error", message: data.message || "error" }));
      } catch {}
      return;
    }

    const kind = data.kind;
    if (kind === "create") {
      if (attRoom || attSlot !== null) {
        ws.send(JSON.stringify({ type: "error", message: "Ya estás en una sala." }));
        return;
      }
      const code = this.makeCode();
      const hostName = cleanName(data.payload && data.payload.name, "Jugador 1");
      this.rooms.set(code, {
        sockets: [ws, null],
        lastSnapshot: null,
        hostName,
        guestName: "",
        started: false,
        createdAt: Date.now(),
      });
      ws.serializeAttachment({ room: code, slot: 0 });
      ws.send(JSON.stringify({ type: "room", code, player: 0, host: hostName, guest: "" }));
      await this.persist();
      return;
    }

    if (kind === "join") {
      if (attRoom || attSlot !== null) {
        ws.send(JSON.stringify({ type: "error", message: "Ya estás en una sala." }));
        return;
      }
      const code = String(data.room || "").trim().toUpperCase();
      const room = this.rooms.get(code);
      if (!room || !room.sockets[0]) {
        ws.send(JSON.stringify({ type: "error", message: "sala no encontrada" }));
        return;
      }
      if (room.started || room.lastSnapshot) {
        ws.send(JSON.stringify({ type: "error", message: "la partida ya ha empezado" }));
        return;
      }
      if (room.sockets[1]) {
        ws.send(JSON.stringify({ type: "error", message: "sala llena" }));
        return;
      }
      const guestName = cleanName(data.payload && data.payload.name, "Jugador 2");
      room.sockets[1] = ws;
      room.guestName = guestName;
      ws.serializeAttachment({ room: code, slot: 1 });
      ws.send(JSON.stringify({ type: "room", code, player: 1, host: room.hostName || "Jugador 1", guest: guestName }));
      try { room.sockets[0]?.send(JSON.stringify({ type: "peer_joined", slot: 1, name: guestName })); } catch {}
      if (room.lastSnapshot) ws.send(JSON.stringify(room.lastSnapshot));
      await this.persist();
      return;
    }

    if (!attRoom || attSlot === null) return;
    const room = this.rooms.get(attRoom);
    if (!room || room.sockets[attSlot] !== ws) return;
    if (kind === "start") {
      room.started = true;
      await this.persist();
    }

    if (kind === "save_pool") {
      const p = data.payload || {};
      if (p.name) {
        this.pools[p.name] = String(p.ids || "").split(",").map((s) => s.trim()).filter(Boolean);
        await this.persist();
      }
      return;
    }

    let action = data;
    if (kind === "start" && typeof action.payload?.pool === "string" && action.payload.pool.startsWith("saved:")) {
      const ids = this.pools[action.payload.pool.slice(6)] || [];
      action = JSON.parse(JSON.stringify(action));
      action.payload.pool = "custom:" + ids.join(",");
    }
    const host = room.sockets[0];
    if (host) {
      try {
        host.send(JSON.stringify({ type: "host_action", from: attSlot, action }));
      } catch {}
    }
  }

  async webSocketClose(ws) {
    await this.load();
    const att = ws.deserializeAttachment() || {};
    const room = att.room ? this.rooms.get(att.room) : undefined;
    const slot = att.slot;
    if (!room || (slot !== 0 && slot !== 1) || room.sockets[slot] !== ws) return;
    room.sockets[slot] = null;
    if (slot === 1) room.guestName = "";
    const other = room.sockets[1 - slot];
    if (other) {
      try { other.send(JSON.stringify({ type: "peer_left", slot })); } catch {}
    }
    if (!room.sockets[0]) {
      this.rooms.delete(att.room);
    }
    await this.persist();
  }

  async webSocketError(ws) {
    await this.webSocketClose(ws);
  }
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const id = env.ROOMS.idFromName("global");
    if (url.pathname === "/api/rooms") {
      return env.ROOMS.get(id).fetch(request);
    }
    if (url.pathname !== "/ws") {
      return new Response("Opening Auction WS", { status: 200 });
    }
    if ((request.headers.get("Upgrade") || "").toLowerCase() !== "websocket") {
      return new Response("expected websocket", { status: 426 });
    }
    return env.ROOMS.get(id).fetch(request);
  },
};
