use crate::avm1::activation::Activation;
use crate::avm1::error::Error;
use crate::avm1::property_decl::{DeclContext, StaticDeclarations};
use crate::avm1::{Object, Value};
use crate::avm1_stub;
use crate::display_object::{TDisplayObject, TInteractiveObject, scaleform_top_most_entity};
use swf::Point;

const OBJECT_DECLS: StaticDeclarations = declare_static_properties! {
    "show" => method(show_mouse; DONT_DELETE | DONT_ENUM | READ_ONLY);
    "hide" => method(hide_mouse; DONT_DELETE | DONT_ENUM | READ_ONLY);
    "getTopMostEntity" => method(get_top_most_entity; DONT_DELETE | DONT_ENUM | READ_ONLY);
    "setTrailer" => method(set_trailer; DONT_DELETE | DONT_ENUM | READ_ONLY);
    "setTrailerPosition" => method(set_trailer_position; DONT_DELETE | DONT_ENUM | READ_ONLY);
    "setTrailerMode" => method(set_trailer_mode; DONT_DELETE | DONT_ENUM | READ_ONLY);
};

pub fn create<'gc>(context: &mut DeclContext<'_, 'gc>) -> Object<'gc> {
    let mouse = Object::new(context.strings, Some(context.object_proto));
    context.define_properties_on(mouse, OBJECT_DECLS(context));
    mouse
}

pub fn show_mouse<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Object<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    let was_visible = activation.context.ui.mouse_visible();
    activation.context.ui.set_mouse_visible(true);
    Ok(if was_visible { 0 } else { 1 }.into())
}

pub fn hide_mouse<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Object<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    let was_visible = activation.context.ui.mouse_visible();
    activation.context.ui.set_mouse_visible(false);
    Ok(if was_visible { 0 } else { 1 }.into())
}

/// Scaleform's `Mouse.getTopMostEntity` (`GASMouseCtorFunction::GetTopMostEntity` 0x009BF800):
/// accepts `()`, `(testAll [, mouseIndex])`, `(mouseIndex)`, or `(x, y [, testAll])`.
pub fn get_top_most_entity<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Object<'gc>,
    args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    let mut test_all = true;
    let mut use_mouse = true;
    let mut mouse_index: u32 = 0;

    if let Some(arg0) = args.first() {
        if matches!(arg0, Value::Bool(_)) {
            test_all = arg0.as_bool(activation.swf_version());
            if let Some(arg1) = args.get(1) {
                mouse_index = arg1.coerce_to_u32(activation)?;
            }
        } else if args.len() == 1 {
            if !matches!(arg0, Value::Undefined | Value::Null) {
                mouse_index = arg0.coerce_to_u32(activation)?;
            }
        } else {
            if let Some(arg2) = args.get(2)
                && !matches!(arg2, Value::Undefined)
            {
                test_all = arg2.as_bool(activation.swf_version());
            }
            use_mouse = false;
        }
    }

    let point = if use_mouse {
        if mouse_index > 0 {
            return Ok(Value::Undefined);
        }
        *activation.context.mouse_position
    } else {
        let x = args[0].coerce_to_f64(activation)?;
        let y = args[1].coerce_to_f64(activation)?;
        if !x.is_finite() || !y.is_finite() {
            return Ok(Value::Undefined);
        }
        let local = Point::from_pixels(x, y);
        if let Some(root) = activation.context.stage.root_clip() {
            root.local_to_global(local)
        } else {
            local
        }
    };

    let Some(entity) = scaleform_top_most_entity(activation.context, point, test_all) else {
        return Ok(Value::Undefined);
    };
    Ok(entity
        .as_displayobject()
        .object1()
        .map(Value::Object)
        .unwrap_or(Value::Undefined))
}

fn set_trailer<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Object<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    avm1_stub!(activation, "Mouse", "setTrailer");
    Ok(Value::Undefined)
}

fn set_trailer_position<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Object<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    avm1_stub!(activation, "Mouse", "setTrailerPosition");
    Ok(Value::Undefined)
}

fn set_trailer_mode<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Object<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    avm1_stub!(activation, "Mouse", "setTrailerMode");
    Ok(Value::Undefined)
}
