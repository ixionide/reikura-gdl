use crate::{
    Vm,
    instruction::{InstructionInfo, Value},
};

pub fn ihk(vm: &mut Vm, _info: InstructionInfo) -> anyhow::Result<()> {
    let Vm {
        input, parser, ctx, ..
    } = vm;

    let id: u8 = parser.read_param()?;
    let mut neighbors = [0u8; 4];
    for n in &mut neighbors {
        let id: Value = parser.read_param()?;
        *n = u8::try_from(id.eval(ctx))?;
    }
    let mut unknown = [0u8; 4];
    for u in &mut unknown {
        let id: Value = parser.read_param()?;
        *u = u8::try_from(id.eval(ctx))?;
    }

    input.insert_keymap(id, neighbors, unknown);

    Ok(())
}
