use crate::{Vm, instruction::InstructionInfo};

pub fn pcmon(vm: &mut Vm, _info: InstructionInfo) -> anyhow::Result<()> {
    let _unknown: u8 = vm.parser.read_param()?;

    if let Err(_err) = vm.audio.play_voice(None) {
        // TODO: log
    }

    Ok(())
}
