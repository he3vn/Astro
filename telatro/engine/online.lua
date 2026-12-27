--Now i need to build the actual system :sob good luck to me ig
--Its like the lua part of the online mode
local ASTRO=G.ASTRO_ONLINE or {}
G.ASTRO_ONLINE=ASTRO
local IN_FILE="astro_net_in.json"
local OUT_FILE="astro_net_out.json"
--This is going to be js the basic variables of the current game like if the menu is open and other info ima js do it quick
ASTRO.snap=nil 
ASTRO.in_menu=false
ASTRO.menu_key=nil
ASTRO.wait_started=0
ASTRO.in_match=false
ASTRO.match=nil
ASTRO.hud=nil
ASTRO.hud_ref={}
ASTRO.hud_ref.opp_name=""
ASTRO.hud_ref.opp_line=""
ASTRO.hud_ref.seed_line=""
ASTRO.input={}
ASTRO.last_result_id=0
ASTRO.input.name=""
ASTRO.input_error=nil 
ASTRO.notice=nil
ASTRO.sent_finished=nil
ASTRO.was_in_run=false
ASTRO.last_progress=nil
ASTRO.last_result=nil
ASTRO.outbox={}
ASTRO.poll_t=0
-- since lua hhas no json support so umm this js like make the string in quotes nad js replaces the character json doesnt allow and yh idk what library to use
function astro_fix_text(text)
    text=tostring(text)
    local answer=""
    local i=1
    while i<= #text do
        local ch=string.sub(text,i,i)
        if ch== '"' then
            answer = answer .. '\\"'
        elseif ch== '\\' then
            answer = answer .. '\\\\'
        elseif ch== '\n' then
            answer = answer .. '\\n'
        elseif ch== '\r' then
            answer = answer .. '\\r'
        elseif ch== '\t' then
            answer = answer .. '\\t'
        elseif string.byte(ch)<32 then
            answer=answer.. ' '
        else
            answer=answer..ch
        end
        i=i+1
    end
    return answer
end

--so this js turns like lua values to json since its not compatible things like nil to null
function astro_to_json(value)
    local kind=type(value)
    if kind=="nil" then
        return "null"
    end
    if kind=="boolean" then
        if value==true then
            return "true"
        else
            return "false"
        end
    end
    if kind=="number" then
        if value  ~= value then
            return "null"
        end
        if value==math.huge then
            return "null"
        end
        if value==-math.huge then
            return "null"
        end
        return tostring(value)
    end
    if kind=="string" then
        return '"' .. astro_fix_text(value) .. '"'
    end
    if kind=="table" then
        local count=0
        local only_numbers=true
        for k,v in pairs(value) do
            count=count+1
            if type(k)  ~= "number" then
                only_numbers=false
            end
        end
        local is_a_list=false
        if count >0 then
            if only_numbers==true then
                if count==#value then
                    is_a_list=true
                end
            end
        end
        if is_a_list == true then
            --So this makes a json list
            local out= "["
            local i=1
            while i<=#value do
                if i>1 then
                    out=out..","
                end
                out=out..astro_to_json(value[i])
                i=i+1
            end
            out=out.."]"
            return out
        else
            --now this one is js a json object ok let me stop commenting :sob
            local out= "{"
            local first=true
            for k,v in pairs(value) do
                if v ~=nil then
                    if first==false then
                        out=out..","
                    end
                    out = out .. '"' .. astro_fix_text(tostring(k)) .. '":' .. astro_to_json(v)
                    first=false
                end
            end
            out=out.."}"
            return out
        end
    end
    return "null"
end
--
astro_json_text=""
astro_json_pos=1
astro_json_len=0
--this is like.strip it js skips the empty spaces between things or like strings
function astro_skip_spaces()
    local keep_going=true
    while keep_going==true do
        if astro_json_pos >astro_json_len then 
            keep_going=false
        else
            local ch=string.sub(astro_json_text,astro_json_pos,astro_json_pos)
            if ch == " " or ch == "\n" or ch == "\r" or ch == "\t" then
                astro_json_pos=astro_json_pos+1
            else
                keep_going=false
            end
        end
    end
end
--this is js like "remove" i could say the quotes from a word
function astro_read_string()
    astro_json_pos=astro_json_pos+1
    local answer=""
    local done=false
    while done==false do
        if astro_json_pos>astro_json_len then
            done=true
        else
            local ch=string.sub(astro_json_text,astro_json_pos,astro_json_pos)
            if ch == '"' then
                astro_json_pos=astro_json_pos+1
                done=true
            elseif ch== '\\' then
                astro_json_pos=astro_json_pos+1
                local next_ch=string.sub(astro_json_text,astro_json_pos,astro_json_pos)
                if next_ch=="n" then
                    answer=answer .. "\n"
                elseif next_ch=="t" then
                    answer=answer .. "\t"
                elseif next_ch=="r" then
                    answer=answer .. "\r"
                elseif next_ch=="u" then
                    local hex=string.sub(astro_json_text,astro_json_pos+1,astro_json_pos+4)
                    local code=tonumber(hex,16)
                    if code==nil then
                        answer=answer.."?"
                    elseif code<128 then
                        answer=answer.. string.char(code)
                    else
                        answer=answer.."?"
                    end
                    astro_json_pos=astro_json_pos+4
                else
                    answer=answer .. next_ch
                end
                astro_json_pos=astro_json_pos+1
            else
                answer=answer .. ch
                astro_json_pos=astro_json_pos +1
            end
        end
    end
    return answer
end

function astro_read_number()
    local answer=""
    local done=false
    while done==false do
        if astro_json_pos>astro_json_len then
            done=true
        else
            local ch=string.sub(astro_json_text,astro_json_pos,astro_json_pos)
            if ch=="-"or ch=="+"or ch=="."or ch=="e" or ch=="E" then
                answer=answer .. ch
                astro_json_pos=astro_json_pos+1
            elseif ch>="0" and ch<="9" then
                answer=answer .. ch
                astro_json_pos=astro_json_pos+1
            else
                done=true
            end
        end
    end
    if answer=="" then
        return nil
    end
    local num=tonumber(answer)
    if num==nil then
        num=0
    end
    return num
end

function astro_read_object()
    astro_json_pos=astro_json_pos+1
    local result={}
    astro_skip_spaces()
    if string.sub(astro_json_text,astro_json_pos,astro_json_pos)== "}" then
        astro_json_pos=astro_json_pos+1
        return result
    end
    local done=false
    while done==false do
        astro_skip_spaces()

        local key=astro_read_string()
        astro_skip_spaces()
        astro_json_pos=astro_json_pos+1
        local value=astro_read_value()
        if value ~=nil then
            result[key]=value
        end
        astro_skip_spaces()
        local ch=string.sub(astro_json_text,astro_json_pos,astro_json_pos)
        astro_json_pos=astro_json_pos+1
        if ch== "}" then
            done=true
        else
        end
    end
    return result
end
--wont comment a lot its js reading stuff from json
function astro_read_array()
    astro_json_pos=astro_json_pos+1
    local result={}
    astro_skip_spaces()
    if string.sub(astro_json_text,astro_json_pos,astro_json_pos)== "]" then
        astro_json_pos=astro_json_pos+1
        return result
    end
    local done=false
    while done==false do
        local value=astro_read_value()
        if value  ~= nil then
            result[#result +1]=value
        end

        astro_skip_spaces()

        local ch=string.sub(astro_json_text,astro_json_pos,astro_json_pos)
        astro_json_pos=astro_json_pos+1
        if ch== "]" then
            done=true
        else
        end
    end
    return result
end
--So this js reads any value since it js uses the functions i made before and js yh instead of calling it all at a time i get a type of like global scope fonction for each
function astro_read_value()
    astro_skip_spaces()
    local ch=string.sub(astro_json_text,astro_json_pos,astro_json_pos)

    if ch == '"' then
        return astro_read_string()
    end

    if ch== "{" then
        return astro_read_object()
    end
    if ch== "[" then
        return astro_read_array()
    end
    if string.sub(astro_json_text,astro_json_pos,astro_json_pos+3)=="true" then
        astro_json_pos=astro_json_pos+4
        return true
    end
    if string.sub(astro_json_text,astro_json_pos,astro_json_pos+4)=="false" then
        astro_json_pos=astro_json_pos+5
        return false
    end
    if string.sub(astro_json_text,astro_json_pos,astro_json_pos+3)=="null" then
        astro_json_pos=astro_json_pos+4
        return nil
    end
    return astro_read_number()
end

-- i really worked hard on this but the rest of this is ai generated no time has been tracked.
function astro_from_json(text)
    astro_json_text=text
    astro_json_pos=1
    astro_json_len=#text
    local worked=false
    local value=nil
    local ok,thing=pcall(astro_read_value)
    if ok==true then
        worked=true
        value=thing
    end
    astro_json_text=""
    astro_json_pos=1
    astro_json_len=0
    if worked==true then
        return value
    else
        return nil
    end
end

function ASTRO.send(cmd)
    ASTRO.outbox[#ASTRO.outbox+1]=cmd
end

function astro_flush_outbox()
    if #ASTRO.outbox==0 then
        return
    end
    if love.filesystem.getInfo(OUT_FILE) then
        return
    end
    local cmd=ASTRO.outbox[1]
    local i=1
    while i < #ASTRO.outbox do
        ASTRO.outbox[i]=ASTRO.outbox[i+1]
        i=i+1
    end
    ASTRO.outbox[#ASTRO.outbox]=nil
    love.filesystem.write(OUT_FILE,astro_to_json(cmd))
end

function astro_poll_snapshot()
    if not love.filesystem or not love.filesystem.getInfo(IN_FILE) then
        return
    end
    local data=love.filesystem.read(IN_FILE)
    if data ~= nil and data ~= "" then
        local val=astro_from_json(data)
        if type(val)=="table" then
            ASTRO.snap=val
        end
    end
end

function astro_row(child1,child2,child3,child4,child5)
    local kids={}
    if child1 ~= nil then
        kids[#kids+1]=child1
    end
    if child2 ~= nil then
        kids[#kids+1]=child2
    end
    if child3 ~= nil then
        kids[#kids+1]=child3
    end
    if child4 ~= nil then
        kids[#kids+1]=child4
    end
    if child5 ~= nil then
        kids[#kids+1]=child5
    end
    local node={}
    node.n=G.UIT.R
    node.config={}
    node.config.align="cm"
    node.config.padding=0.08
    node.nodes=kids
    return node
end

function astro_title(text)
    local node={}
    node.n=G.UIT.T
    node.config={}
    node.config.text=text
    node.config.scale=0.55
    node.config.colour=G.C.UI.TEXT_LIGHT
    node.config.shadow=true
    return astro_row(node)
end

function astro_line(text,scale,colour)
    local node={}
    node.n=G.UIT.T
    node.config={}
    node.config.text=text
    if scale==nil then
        node.config.scale=0.38
    else
        node.config.scale=scale
    end
    if colour==nil then
        node.config.colour=G.C.UI.TEXT_LIGHT
    else
        node.config.colour=colour
    end
    node.config.shadow=true
    return astro_row(node)
end

function astro_button(label,func,colour,id,minw)
    if colour==nil then
        colour=G.C.BLUE
    end
    if minw==nil then
        minw=2.6
    end
    local button_id=id
    if button_id==nil then
        button_id=func
    end
    local b=UIBox_button{
        id=button_id,
        label={label},
        button=func,
        colour=colour,
        minw=minw,
        minh=0.85,
        scale=0.42,
        col=true
    }
    return b
end

function ASTRO.build_contents(key)
    local view=key
    local bar=string.find(key,"|",1,true)
    if bar ~= nil then
        view=string.sub(key,1,bar-1)
    end

    local s=ASTRO.snap
    if s==nil then
        s={}
    end

    if view=="loading" then
        local nodes={}
        nodes[#nodes+1]=astro_title("ONLINE RACE")
        nodes[#nodes+1]=astro_line("Finding player...")
        return nodes
    end

    if view=="offline" then
        local nodes={}
        nodes[#nodes+1]=astro_title("ONLINE RACE")
        nodes[#nodes+1]=astro_line("Online is not available in this build.",0.38,G.C.RED)
        nodes[#nodes+1]=astro_line("online.js did not start.",0.32)
        return nodes
    end

    if view=="name" then
        local nodes={}
        nodes[#nodes+1]=astro_title("ONLINE RACE")
        nodes[#nodes+1]=astro_line("Choose a username. You only do this once.",0.36)

        local box=create_text_input({w=4,max_length=16,prompt_text="Username",ref_table=ASTRO.input,ref_value="name"})
        nodes[#nodes+1]=astro_row(box)

        local err=ASTRO.input_error
        if err==nil then
            err=s.notice
        end
        if err ~= nil then
            nodes[#nodes+1]=astro_line(tostring(err),0.34,G.C.RED)
        end

        nodes[#nodes+1]=astro_row(astro_button("CONNECT","astro_online_connect",G.C.GREEN,nil,3))
        return nodes
    end

    if view=="connecting" then
        local nodes={}
        nodes[#nodes+1]=astro_title("ONLINE RACE")
        nodes[#nodes+1]=astro_line("Finding player...")
        local note=s.notice
        if note==nil then
            note="Connecting to the server."
        end
        local note_colour=G.C.UI.TEXT_LIGHT
        if s.notice ~= nil then
            note_colour=G.C.RED
        end
        nodes[#nodes+1]=astro_line(tostring(note),0.34,note_colour)
        nodes[#nodes+1]=astro_row(astro_button("CHANGE NAME","astro_online_change_name",G.C.GREY,nil,3))
        return nodes
    end

    if view=="challenged" then
        local nodes={}
        nodes[#nodes+1]=astro_title("ONLINE RACE")
        nodes[#nodes+1]=astro_line(tostring(s.challengeFrom) .. " wants to race you!",0.45)
        nodes[#nodes+1]=astro_line("Same seed. First to Ante 8 wins.",0.34)
        local accept=astro_button("ACCEPT","astro_online_accept",G.C.GREEN,nil,2.4)
        local decline=astro_button("DECLINE","astro_online_decline",G.C.RED,nil,2.4)
        nodes[#nodes+1]=astro_row(accept,decline)
        return nodes
    end

    if view=="waiting" then
        local nodes={}
        nodes[#nodes+1]=astro_title("ONLINE RACE")
        nodes[#nodes+1]=astro_line("Finding player...")
        nodes[#nodes+1]=astro_line("Waiting for " .. tostring(s.waitingFor) .. " to accept...",0.42)
        nodes[#nodes+1]=astro_row(astro_button("CANCEL","astro_online_cancel",G.C.RED,nil,2.4))
        return nodes
    end

    local nodes={}
    nodes[#nodes+1]=astro_title("ONLINE RACE")
    nodes[#nodes+1]=astro_line("Playing as " .. tostring(s.name),0.4)
    nodes[#nodes+1]=astro_line("Finding player...",0.42)

    local players=s.players
    if players==nil then
        players={}
    end

    local others=0
    local i=1
    while i <= #players do
        local p=players[i]
        if p.name ~= s.name then
            others=others+1
            local label=tostring(p.name)
            local colour=G.C.BLUE
            if p.state=="match" then
                label=label .. " (racing)"
                colour=G.C.GREY
            elseif p.state=="waiting" then
                label=label .. " (waiting)"
                colour=G.C.GREY
            elseif p.state=="challenged" then
                label=label .. " (challenged)"
                colour=G.C.GREY
            end
            local btn=astro_button(label,"astro_online_challenge",colour,"astro_p_" .. tostring(p.name),3.6)
            nodes[#nodes+1]=astro_row(btn)
        end
        i=i+1
    end

    if others==0 then
        nodes[#nodes+1]=astro_line("No other players online yet. Ask a friend to open Online.",0.34)
    end

    local msg=s.notice
    if msg==nil then
        msg=ASTRO.notice
    end
    if msg ~= nil then
        nodes[#nodes+1]=astro_line(tostring(msg),0.34,G.C.RED)
    end

    nodes[#nodes+1]=astro_row(astro_button("CHANGE NAME","astro_online_change_name",G.C.GREY,nil,3))
    return nodes
end

function ASTRO.menu_key_now()
    local s=ASTRO.snap
    if s==nil then
        if (ASTRO.wait_started or 0) > 3 then
            return "offline"
        end
        return "loading"
    end

    if s.name==nil then
        local a=tostring(s.notice or "")
        local b=tostring(ASTRO.input_error or "")
        return "name|" .. a .. "|" .. b
    end

    if s.connected ~= true then
        return "connecting|" .. tostring(s.notice or "")
    end

    if s.challengeFrom ~= nil then
        return "challenged|" .. tostring(s.challengeFrom)
    end

    if s.waitingFor ~= nil then
        return "waiting|" .. tostring(s.waitingFor)
    end

    local sig=""
    local players=s.players
    if players==nil then
        players={}
    end
    local i=1
    while i <= #players do
        local p=players[i]
        if p.name ~= s.name then
            if sig ~= "" then
                sig=sig .. ","
            end
            sig=sig .. tostring(p.name) .. ":" .. tostring(p.state)
        end
        i=i+1
    end

    return "list|" .. tostring(s.name) .. "|" .. sig .. "|" .. tostring(s.notice or "") .. "|" .. tostring(ASTRO.notice or "")
end

function ASTRO.rebuild_menu(key)
    ASTRO.menu_key=key
    G.FUNCS.overlay_menu{
        definition=create_UIBox_generic_options({
            contents=ASTRO.build_contents(key),
            back_func="astro_online_close",
            minw=7,
        })
    }
    G.SETTINGS.paused=true
end

function ASTRO.open_menu()
    ASTRO.in_menu=true
    ASTRO.menu_key=nil
    ASTRO.input_error=nil
    ASTRO.notice=nil
    ASTRO.wait_started=0
    G.SETTINGS.paused=true
    ASTRO.send({cmd="open"})
end

function ASTRO.make_hud()
    local r=ASTRO.hud_ref

    local top={}
    top.n=G.UIT.R
    top.config={align="cm",padding=0.04}
    top.nodes={}

    local t1={}
    t1.n=G.UIT.T
    t1.config={text="ONLINE RACE vs ",scale=0.3,colour=G.C.UI.TEXT_LIGHT,shadow=true}
    top.nodes[#top.nodes+1]=t1

    local t2={}
    t2.n=G.UIT.T
    t2.config={ref_table=r,ref_value="opp_name",scale=0.3,colour=G.C.WHITE,shadow=true}
    top.nodes[#top.nodes+1]=t2

    local middle={}
    middle.n=G.UIT.R
    middle.config={align="cm",padding=0.04}
    middle.nodes={}

    local t3={}
    t3.n=G.UIT.T
    t3.config={ref_table=r,ref_value="opp_line",scale=0.32,colour=G.C.UI.TEXT_LIGHT,shadow=true}
    middle.nodes[#middle.nodes+1]=t3

    local bottom={}
    bottom.n=G.UIT.R
    bottom.config={align="cm",padding=0.04}
    bottom.nodes={}

    local t4={}
    t4.n=G.UIT.T
    t4.config={ref_table=r,ref_value="seed_line",scale=0.26,colour=G.C.UI.TEXT_LIGHT,shadow=true}
    bottom.nodes[#bottom.nodes+1]=t4

    local root={}
    root.n=G.UIT.ROOT
    root.config={align="cm",colour=G.C.L_BLACK,r=0.1,emboss=0.05,padding=0.08,minw=2.9}
    root.nodes={}
    root.nodes[#root.nodes+1]=top
    root.nodes[#root.nodes+1]=middle
    root.nodes[#root.nodes+1]=bottom

    ASTRO.hud=UIBox{
        definition=root,
        config={major=G.ROOM_ATTACH,align="cr",offset={x=-0.2,y=0},bond="Weak"},
    }
end

function astro_remove_hud()
    if ASTRO.hud ~= nil then
        ASTRO.hud:remove()
        ASTRO.hud=nil
    end
end

function ASTRO.begin_match(m)
    ASTRO.in_match=true
    ASTRO.match=m
    ASTRO.sent_finished=nil
    ASTRO.was_in_run=false
    ASTRO.last_progress=nil

    local opp=m.opponent
    if opp==nil then
        opp="?"
    end
    ASTRO.hud_ref.opp_name=tostring(opp)
    ASTRO.hud_ref.opp_line="Ante 1 - Round 1"
    ASTRO.hud_ref.seed_line="Seed " .. tostring(m.seed or "")

    if ASTRO.in_menu==true then
        ASTRO.in_menu=false
        ASTRO.menu_key=nil
    end

    if G.OVERLAY_MENU then
        G.FUNCS.exit_overlay_menu()
    end

    G.SETTINGS.tutorial_complete=true
    ASTRO.make_hud()

    G.FUNCS.start_run(nil,{stake=1,seed=m.seed})
end

function ASTRO.finish(won)
    if ASTRO.in_match==false then
        return
    end
    if ASTRO.sent_finished ~= nil then
        return
    end
    if ASTRO.match==nil then
        return
    end

    if won==true then
        ASTRO.sent_finished="win"
    else
        ASTRO.sent_finished="lose"
    end

    local ante=1
    local round=0
    if G.GAME ~= nil then
        if G.GAME.round_resets ~= nil then
            ante=G.GAME.round_resets.ante
            if ante==nil then
                ante=1
            end
        end
        round=G.GAME.round
        if round==nil then
            round=0
        end
    end

    local won_value=false
    if won==true then
        won_value=true
    end

    ASTRO.send({
        cmd="finished",
        matchId=ASTRO.match.id,
        won=won_value,
        ante=ante,
        round=round
    })
end

function ASTRO.show_result(r)
    local opp="Opponent"
    if r.opponent ~= nil then
        opp=tostring(r.opponent)
    end

    local title_text=opp .. " WINS THE RACE!"
    if r.win==true then
        title_text="YOU WIN THE RACE!"
    end

    local detail="The race is over."
    if r.reason=="opponent_finish" then
        detail=opp .. " reached Ante 8 first."
    elseif r.reason=="opponent_out" then
        detail=opp .. " lost their run."
    elseif r.reason=="opponent_left" then
        detail=opp .. " left the race."
    elseif r.reason=="finish" then
        detail="You reached Ante 8 first."
    elseif r.reason=="out" then
        detail="You lost your run."
    end

    local nodes={}
    nodes[#nodes+1]=astro_title(title_text)
    nodes[#nodes+1]=astro_line(detail,0.38)
    local keep=astro_button("KEEP PLAYING","astro_online_keep_playing",G.C.GREEN,nil,3)
    local menu=astro_button("MAIN MENU","astro_online_main_menu",G.C.RED,nil,3)
    nodes[#nodes+1]=astro_row(keep,menu)

    G.SETTINGS.paused=true
    G.FUNCS.overlay_menu{
        definition=create_UIBox_generic_options({
            no_back=true,
            contents=nodes,
        })
    }
end

function astro_handle_result(r)
    ASTRO.last_result_id=r.id
    ASTRO.last_result=r

    local was_online=ASTRO.in_match
    local sent=ASTRO.sent_finished

    ASTRO.in_match=false
    ASTRO.match=nil
    ASTRO.sent_finished=nil
    ASTRO.was_in_run=false

    astro_remove_hud()

    if was_online==true and sent==nil then
        local in_run=false
        if G.GAME ~= nil then
            if G.STATE ~= G.STATES.MENU and G.STATE ~= G.STATES.GAME_OVER then
                in_run=true
            end
        end
        if in_run==true then
            ASTRO.show_result(r)
        end
    end
end

function astro_tick_match()
    if ASTRO.in_match==false then
        return
    end
    if ASTRO.match==nil then
        return
    end

    local s=ASTRO.snap
    if s ~= nil then
        if s.opponent ~= nil then
            local o=s.opponent
            local opp_name=o.name
            if opp_name==nil then
                opp_name=ASTRO.match.opponent
            end
            if opp_name==nil then
                opp_name="?"
            end
            ASTRO.hud_ref.opp_name=tostring(opp_name)

            local opp_ante=o.ante
            if opp_ante==nil then
                opp_ante=1
            end
            local opp_round=o.round
            if opp_round==nil then
                opp_round=0
            end
            ASTRO.hud_ref.opp_line="Ante " .. tostring(opp_ante) .. " - Round " .. tostring(opp_round)
        end
    end

    if G.GAME==nil then
        return
    end

    if G.STATE ~= G.STATES.MENU then
        ASTRO.was_in_run=true
    end

    if ASTRO.was_in_run==true then
        local ante=1
        if G.GAME.round_resets ~= nil then
            ante=G.GAME.round_resets.ante
            if ante==nil then
                ante=1
            end
        end
        local round=G.GAME.round
        if round==nil then
            round=0
        end

        local need_to_send=false
        local lp=ASTRO.last_progress
        if lp==nil then
            need_to_send=true
        elseif lp.ante ~= ante then
            need_to_send=true
        elseif lp.round ~= round then
            need_to_send=true
        end

        if need_to_send==true then
            ASTRO.last_progress={}
            ASTRO.last_progress.ante=ante
            ASTRO.last_progress.round=round
            ASTRO.send({
                cmd="progress",
                matchId=ASTRO.match.id,
                ante=ante,
                round=round
            })
        end

        if G.STATE==G.STATES.GAME_OVER then
            ASTRO.finish(false)
        elseif G.STATE==G.STATES.MENU then
            ASTRO.finish(false)
        end
    end
end

function ASTRO.update(dt)
    ASTRO.poll_t=ASTRO.poll_t-dt
    if ASTRO.poll_t <= 0 then
        ASTRO.poll_t=0.1
        pcall(astro_poll_snapshot)
        pcall(astro_flush_outbox)

        local s=ASTRO.snap
        if s ~= nil then
            if s.match ~= nil and ASTRO.in_match == false then
                pcall(ASTRO.begin_match, s.match)
            end
            if s.result ~= nil then
                if s.result.id ~= ASTRO.last_result_id then
                    pcall(astro_handle_result, s.result)
                end
            end
        end
    end

    if ASTRO.in_menu==true then
        ASTRO.wait_started=ASTRO.wait_started+dt
        local key=ASTRO.menu_key_now()
        if key ~= ASTRO.menu_key then
            ASTRO.rebuild_menu(key)
        end
    end

    pcall(astro_tick_match)
end

G.FUNCS.astro_online_connect = function(e)
    local n=ASTRO.input.name
    if n==nil then
        n=""
    end

    local trimmed=""
    local started=false
    local i=1
    while i <= #n do
        local ch=string.sub(n,i,i)
        if ch ~= " " then
            started=true
            trimmed=trimmed .. ch
        elseif started==true then
            trimmed=trimmed .. ch
        end
        i=i+1
    end
    while #trimmed > 0 do
        local last_ch=string.sub(trimmed,#trimmed,#trimmed)
        if last_ch==" " then
            trimmed=string.sub(trimmed,1,#trimmed-1)
        else
            break
        end
    end
    n=trimmed

    local ok=true
    if #n < 2 then
        ok=false
    elseif #n > 16 then
        ok=false
    else
        local i=1
        while i <= #n do
            local ch=string.sub(n,i,i)
            local is_ok=false
            if ch >= "a" and ch <= "z" then
                is_ok=true
            elseif ch >= "A" and ch <= "Z" then
                is_ok=true
            elseif ch >= "0" and ch <= "9" then
                is_ok=true
            elseif ch=="_" then
                is_ok=true
            end
            if is_ok==false then
                ok=false
            end
            i=i+1
        end
    end

    if ok==false then
        ASTRO.input_error="Use 2-16 letters or numbers."
        ASTRO.input.name=n
        ASTRO.menu_key=nil
        return
    end

    ASTRO.input_error=nil
    ASTRO.notice=nil
    ASTRO.send({cmd="set_name",name=n})
    ASTRO.menu_key=nil
end

G.FUNCS.astro_online_change_name = function(e)
    ASTRO.input.name=""
    ASTRO.input_error=nil
    ASTRO.notice=nil
    ASTRO.send({cmd="change_name"})
    ASTRO.menu_key=nil
end

G.FUNCS.astro_online_challenge = function(e)
    local id=""
    if e ~= nil then
        if e.config ~= nil then
            if e.config.id ~= nil then
                id=e.config.id
            end
        end
    end
    id=tostring(id)

    if string.sub(id,1,8) ~= "astro_p_" then
        return
    end
    local name=string.sub(id,9)

    local s=ASTRO.snap
    if s==nil then
        return
    end

    local players=s.players
    if players==nil then
        players={}
    end

    local i=1
    while i <= #players do
        local p=players[i]
        if p.name==name then
            if p.state ~= "free" then
                ASTRO.notice=name .. " is busy."
            else
                ASTRO.notice=nil
                ASTRO.send({cmd="challenge",to=name})
            end
            ASTRO.menu_key=nil
            return
        end
        i=i+1
    end

    ASTRO.notice=name .. " went offline."
    ASTRO.menu_key=nil
end

G.FUNCS.astro_online_accept = function(e)
    local s=ASTRO.snap
    if s ~= nil then
        if s.challengeFrom ~= nil then
            ASTRO.notice=nil
            ASTRO.send({cmd="accept",from=s.challengeFrom})
            ASTRO.menu_key=nil
        end
    end
end

G.FUNCS.astro_online_decline = function(e)
    local s=ASTRO.snap
    if s ~= nil then
        if s.challengeFrom ~= nil then
            ASTRO.notice=nil
            ASTRO.send({cmd="decline",from=s.challengeFrom})
            ASTRO.menu_key=nil
        end
    end
end

G.FUNCS.astro_online_cancel = function(e)
    ASTRO.notice=nil
    ASTRO.send({cmd="cancel"})
    ASTRO.menu_key=nil
end

G.FUNCS.astro_online_close = function(e)
    G.FUNCS.exit_overlay_menu()
end

G.FUNCS.astro_online_keep_playing = function(e)
    G.FUNCS.exit_overlay_menu()
end

G.FUNCS.astro_online_main_menu = function(e)
    G.FUNCS.exit_overlay_menu()
    G.FUNCS.go_to_menu()
end

local old_exit_overlay_menu=G.FUNCS.exit_overlay_menu
G.FUNCS.exit_overlay_menu = function()
    if ASTRO.in_menu==true then
        ASTRO.in_menu=false
        ASTRO.menu_key=nil
        ASTRO.send({cmd="close"})
    end
    return old_exit_overlay_menu()
end

local old_win_game=win_game
function win_game()
    if ASTRO.in_match==true then
        ASTRO.finish(true)
    end
    return old_win_game()
end

return ASTRO