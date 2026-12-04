use crate::{
    Vm,
    instruction::{AssetName, InstructionInfo, Value},
};

pub fn ihgl(vm: &mut Vm, _info: InstructionInfo) -> anyhow::Result<()> {
    let image_name: AssetName = vm.parser.read_param()?;
    let x: Value = vm.parser.read_param()?;
    let y: Value = vm.parser.read_param()?;

    vm.input.insert_hitmask(
        x.eval(&vm.ctx),
        y.eval(&vm.ctx),
        vm.assets.load_image(image_name)?,
    );

    Ok(())
}
