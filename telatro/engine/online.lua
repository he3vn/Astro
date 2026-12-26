--So for this one it runs every frame and like dt is how much time passed since like the last frame 
function ASTRO.update(dt)
    --so this is like a coutndown so wed dont check the server stuff every single frame every time
    ASTRO.poll_t=(ASTRO.poll_t or 0)- dt
    if ASTRO.poll_t <= 0 then
        ASTRO.poll_T=0.1
        poll_snapshot()
        flush_outbox()
        local s=ASTRO.snap
        -- this js checks with an if so that if the server says u have a match and  ur not in it it starts the match
        if s and s.match and not ASTRO.in_match then
            ASTRO.begin_match(s.match)
        end
    end
    --So this is when u are in the menu when u click on like the button
    if ASTRO.in_menu then
        ASTRO.wait_started=(ASTRO.wait_started or 0) + dt --this is like the time for how long u in the menu
        local jey=ASTRO.menu_key_now()
        if key ~= ASTRO.menu_key then 
            ASTRO.rebuild_menu(key)
        end
    end
    tick_match() --does the in match stuff every frame
end