use anyhow::bail;
use reikura_util::const_iota;

use crate::{
    Vm,
    input::StateStorage,
    instruction::{InstructionInfo, Value},
};

const_iota! {
    u8 = iota,
    FLAG,
    REGISTER,
}

pub fn ih(vm: &mut Vm, _info: InstructionInfo) -> anyhow::Result<()> {
    let Vm {
        input, parser, ctx, ..
    } = vm;

    let id: u8 = parser.read_param()?;

    let x: Value = parser.read_param()?;
    let y: Value = parser.read_param()?;
    let w: Value = parser.read_param()?;
    let h: Value = parser.read_param()?;

    let state_storage: u8 = parser.read_param()?;
    let state_index: u16 = parser.read_param::<u16>()?;
    let unknown: [u8; 3] = parser.read_param()?;

    let state_storage = match state_storage {
        FLAG => StateStorage::Flag,
        REGISTER => StateStorage::Register,
        _ => bail!("unknown hotspot state storage: {state_storage}"),
    };

    input.insert_hotspot(
        id,
        [x.eval(ctx), y.eval(ctx), w.eval(ctx), h.eval(ctx)],
        state_storage,
        state_index,
        unknown,
    );

    Ok(())
}
