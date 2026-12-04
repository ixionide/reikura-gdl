use crate::{
    Vm,
    instruction::{InstructionInfo, Value},
};

pub fn ihkdef(vm: &mut Vm, _info: InstructionInfo) -> anyhow::Result<()> {
    let hotspot_id = vm.parser.read_param::<Value>()?.eval(&vm.ctx);

    vm.input.set_entry_hotspot(u8::try_from(hotspot_id)?);

    Ok(())
}
