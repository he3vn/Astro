//since uhh lua cant really talk to the internet this will js talks for it

//this is the server im using cloudflare cuz im broke and gotta pay my bills :sob
var PROD_SERVER="wss://astro-online.baconking270.workers.dev/ws";
var ASTRO_DIR="/home/web_user/love";
var ASTRO_IN=ASTRO_DIR+"/astro_net_in.json"; 
var ASTRO_OUT=ASTRO_DIR+ "/astro_net_out.json";
var ASTRO_NAME_KEY="astro_online_name";

var astroWanted=false;
var astroSocket=null;
var astroRetry=null;
var astroConnected=false;
var astroName=null;
var astroPlayers= [];
var astroChallengeFrom=null;
var astroWaitingFor=null;
var astroMatch=null;
var astroOpponent=null;
var astroResult=null;
var astroNotice=null;
var astroResultId=0;
var astroWroteOnce=false;

//so this is to remember the user it would be too much request/ a bother if every time it does that even if it wouldnt count here since ima use localstorage but still
try {
    astroName=window.localStorage.getItem(ASTRO_NAME_KEY) || null;
} catch(e) {
    astroName=null;
}
function astroFS() {
  if (window.__astroFS === undefined) {
    return null;
  }
  return window.__astroFS;
}
function astroDirs() {
    var F = astroFS();
    var dirs = [ASTRO_DIR];
    if (F === null) return dirs;
    try {
        var entries = F.readdir(ASTRO_DIR);
        for (var i = 0; i < entries.length; i++) {
            var name = entries[i];
            if (name === "." || name === "..") continue;
            var full = ASTRO_DIR + "/" + name;
            try {
                if (F.isDir(F.stat(full).mode)) {
                    dirs.push(full);
                }
            } catch (e) {}
        }
    } catch (e) {}
    return dirs;
}
function astroWriteSnap() {
    var F=astroFS();
    if (F===null) {
        return;
    }
    var snap={
        connected: astroConnected,
        name: astroName,
        players: astroPlayers,
        challengeFrom: astroChallengeFrom,
        waitingFor: astroWaitingFor,
        match: astroMatch,
        opponent: astroOpponent,
        result: astroResult,
        notice: astroNotice
    };
    var data = JSON.stringify(snap);
    var dirs = astroDirs();
    for (var i = 0; i < dirs.length; i++) {
        try {
            F.writeFile(dirs[i] + "/astro_net_in.json", data);
            astroWroteOnce=true;
        } catch(e) {}
    }
}
function astroReadOut() {
    var F=astroFS();
    if (F===null) {
        return null;
    }
    var dirs = astroDirs();
    for (var i = 0; i < dirs.length; i++) {
        var path = dirs[i] + "/astro_net_out.json";
        var text=null;
        try {
            if (F.analyzePath(path).exists===false) {
                continue;
            }
            text=F.readFile(path, {encoding:"utf8"});
            F.unlink(path);
        } catch (e) {
            continue;
        }
        try {
            return JSON.parse(text);
        } catch(e) {
            continue;
        }
    }
    return null;
}
function astroSendServer(msg) {
    if (astroSocket === null || astroSocket.readyState !== 1) {
        return;
    }
    try {
        astroSocket.send(JSON.stringify(msg));
    } catch(e) {}
}
function astroCloseSocket() {
    astroWanted=false;
    if (astroRetry !== null) {
        clearTimeout(astroRetry);
        astroRetry=null;
    }
    if (astroSocket !== null) {
        try {
            astroSocket.close(1000);
        } catch (e) {}
        astroSocket=null;
    }
    astroConnected=false;
}
function astroConnect() {
    if (astroName === null) {
        return;
    }
    if (astroSocket !== null && astroSocket.readyState <= 1) {
        if (astroSocket.readyState ===1) {
            astroSendServer({type: "hello",name:astroName});
        }
        return;
    }
    astroWanted=true;
    var sock=null;
    try {
        sock=new WebSocket(PROD_SERVER);
    } catch(e) {
        astroNotice="Yh gng u cant reach the server cc me ima fix it.";
        astroWriteSnap();
        return;
    }
    astroSocket=sock;
    sock.onopen=function () {
        astroSendServer({type:"hello",name:astroName});
    };
    sock.onmessage=function (ev) {
        var msg=null;
        try {
            msg=JSON.parse(ev.data);
        } catch (e) {
            msg=null;
        }
        if (msg !== null) {
            astroOnServer(msg);
        }
    };
    sock.onerror=function () {};
    sock.onclose=function () {
        if (astroSocket !== sock) {
            return;
        }
        astroSocket=null;
        astroConnected=false;
        if (astroWanted === true) {
            if (astroMatch === null) {
                astroNotice="Server not found.Les try again...";
            }
            astroWriteSnap();
            astroRetry=setTimeout(astroConnect,2000);
        } else {
            astroWriteSnap();
        }
    };
}
function astroOnServer(msg) {
    if (msg.type === "welcome") {
        astroConnected=true;
        astroName=msg.name;
        astroNotice=null;
        astroPlayers=msg.players || [];
        astroChallengeFrom=msg.challengeFrom || null;
        astroWaitingFor=msg.waitingFor || null;
        if (msg.match) {
            astroMatch= { id: msg.match.id, seed: msg.match.seed, opponent: msg.match.opponent };
            var op=msg.match.opponentProgress  || { ante: 1, round: 0 };
            astroOpponent= { name: msg.match.opponent, ante: op.ante, round: op.round };
            astroWanted=true;
        }
        astroWriteSnap();
    } else if (msg.type ==="players") {
        astroPlayers=msg.players || [];
        astroWriteSnap();
    } else if (msg.type ==="challenged") {
        astroChallengeFrom=msg.from;
        astroWriteSnap();
    } else if (msg.type ==="waiting") {
        astroWaitingFor=msg.to;
        astroChallengeFrom=null;
        astroWriteSnap();
    } else if (msg.type==="declined") {
        astroWaitingFor=null;
        astroNotice=msg.by+" declined the race.";
        astroWriteSnap();
    } else if (msg.type ==="challenge_cancelled") {
        astroChallengeFrom=null;
        astroNotice=msg.from+" stopped waiting.";
        astroWriteSnap();
    } else if (msg.type ==="match_start") {
        astroMatch= { id: msg.matchId, seed: msg.seed, opponent: msg.opponent };
        astroOpponent = { name: msg.opponent, ante: 1, round: 0 };
        astroChallengeFrom=null;
        astroWaitingFor=null;
        astroNotice=null;
        astroWanted=true;
        astroWriteSnap();
    } else if (msg.type ==="opponent_progress") {
        if (astroOpponent !== null) {
            astroOpponent.ante=msg.ante;
            astroOpponent.round=msg.round;
        }
        astroWriteSnap();
    } else if (msg.type ==="match_end") {
        astroResultId=astroResultId+1;
        astroResult = { id: astroResultId, win: msg.result === "win", reason: msg.reason, opponent: msg.opponent };
        astroMatch=null;
        astroOpponent=null;
        astroWaitingFor=null;
        astroChallengeFrom=null;
        astroNotice=null;
        astroCloseSocket();
        astroWriteSnap();
    } else if ( msg.type==="error") {
        if (msg.code === "name_taken" || msg.code === "bad_name") {
            try {
                window.localStorage.removeItem(ASTRO_NAME_KEY);
            } catch (e) {}
            astroName=null;
            astroNotice=msg.message  || "Pick another name.";
            astroCloseSocket();
            astroWriteSnap();
        } else {
            astroNotice=msg.message || "Server error.";
            astroWriteSnap();
        }
    }
}
function astroOnCommand(cmd) {
    if (cmd === null || typeof cmd.cmd !== "string") {
        return;
    }
    if (cmd.cmd ==="open") {
        astroNotice=null;
        astroWanted=true;
        if (astroName !== null) {
            astroConnect();
        }
    } else if (cmd.cmd==="close") {
        astroNotice=null;
        if (astroMatch === null) {
            astroPlayers= [];
            astroChallengeFrom=null;
            astroWaitingFor=null;
            astroCloseSocket();
        }
    } else if (cmd.cmd ==="set_name") {
        var newName = String(cmd.name || "").trim();
        if (!/^[A-Za-z0-9_]{2,16}$/.test(newName)) {
            astroNotice="Use 2 to 16 letters or numbers.";
            astroWriteSnap();
        } else {
            astroNotice=null;
            astroName=newName;
            try {
                window.localStorage.setItem(ASTRO_NAME_KEY,newName);
            } catch (e) {}
            astroWanted=true;
            astroWriteSnap();
            astroConnect();
        }
    } else if (cmd.cmd ==="change_name") {
        try {
            window.localStorage.removeItem(ASTRO_NAME_KEY);
        } catch (e) {}
        astroName=null;
        astroNotice=null;
        astroPlayers=[];
        astroChallengeFrom=null;
        astroWaitingFor=null;
        if (astroMatch === null) {
            astroCloseSocket();
        }
        astroWriteSnap();
    } else if (cmd.cmd==="challenge") {
        astroNotice=null;
        astroSendServer({type:"challenge",to:cmd.to});
    } else if (cmd.cmd==="accept") {
        astroSendServer({type:"accept",from:cmd.from});
    } else if (cmd.cmd==="decline") {
        astroSendServer({type:"decline",from:cmd.from});
    } else if (cmd.cmd=="cancel")  {
        astroSendServer({type:"cancel"});
    } else if (cmd.cmd=="progress") {
        if (astroMatch!==null) {
            astroSendServer({type:"progress",matchId:astroMatch.id,ante:cmd.ante,round:cmd.round});
        }
    } else if (cmd.cmd==="finished") {
        if (astroMatch !==null) {
            astroSendServer({type:"finished",matchId:astroMatch.id,won:cmd.won});
            astroWriteSnap();
        }
    }
}
// i really worked hard on this but the rest of this is ai generated no time has been tracked.
var astroLastDirCount=0;
function astroPoll() {
    var cmd=astroReadOut();
    while (cmd !== null) {
        astroOnCommand(cmd);
        cmd=astroReadOut();
    }
    var dirCount = astroDirs().length;
    if (astroWroteOnce === false || dirCount !== astroLastDirCount) {
        astroLastDirCount = dirCount;
        astroWriteSnap();
    }
    if (astroWanted === true && astroSocket === null && astroName !== null) {
        astroConnect();
    }
}
setInterval(astroPoll, 60);
