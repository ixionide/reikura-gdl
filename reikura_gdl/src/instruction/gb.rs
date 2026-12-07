use anyhow::bail;

use crate::{
    Vm,
    instruction::{InstructionInfo, Value},
};

reikura_util::const_iota! {
    u8 = iota,
    NO_XOR, XOR
}

pub fn gb(vm: &mut Vm, _info: InstructionInfo) -> anyhow::Result<()> {
    let (ctx, parser) = (&vm.ctx, &mut vm.parser);

    let id: u8 = parser.read_param::<Value>()?.eval(ctx).try_into()?;
    let [r, g, b]: [u8; 3] = parser.read_param()?;
    let cmd: u8 = parser.read_param()?;
    let x: u32 = parser.read_param::<Value>()?.eval(ctx).try_into()?; // we should handle this and not propagate the error
    let y: u32 = parser.read_param::<Value>()?.eval(ctx).try_into()?;
    let w: u32 = parser.read_param::<Value>()?.eval(ctx).try_into()?;
    let h: u32 = parser.read_param::<Value>()?.eval(ctx).try_into()?;

    let xor = match cmd {
        NO_XOR => false,
        XOR => true,
        _ => bail!("invalid cmd: {cmd}"), // we are being too strict again
    };

    vm.gfx.draw_rect(Some(id), r, g, b, xor, x, y, w, h)?;

    Ok(())
}
