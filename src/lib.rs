use mlua::prelude::*;
use std::fs;
use std::time::SystemTime;

fn get_file_mtime(_: &Lua, path: String) -> LuaResult<Option<u64>> {
    match fs::metadata(&path) {
        Ok(metadata) => match metadata.modified() {
            Ok(time) => match time.duration_since(SystemTime::UNIX_EPOCH) {
                Ok(duration) => Ok(Some(duration.as_secs())),
                Err(_) => Ok(None),
            },
            Err(_) => Ok(None),
        },
        Err(_) => Ok(None),
    }
}

#[mlua::lua_module]
fn file_info(lua: &Lua) -> LuaResult<LuaTable> {
    let exports = lua.create_table()?;
    exports.set("get_mtime", lua.create_function(get_file_mtime)?)?;
    Ok(exports)
}
