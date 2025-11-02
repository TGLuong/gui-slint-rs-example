use std::{cell::RefCell, rc::Rc};

slint::slint! {
    import { VerticalBox} from "std-widgets.slint";

    export global CalcLogic {
        callback button_pressed(string);
    }

    component Button {
        in property <string> text;
        in property <brush> background: @linear-gradient(-20deg, #9cc8f5, #66b0f9);
        min-height: 50px;
        min-width: 50px;
        Rectangle {
            background: ta.pressed ? red : ta.has-hover ? background.darker(20%): background;
            animate background {
                 duration: 100ms;
            }
            border-radius: 4px;
            border-width: 2px;
            border-color: self.background.darker(20%);
            ta := TouchArea {
                clicked => { CalcLogic.button_pressed(root.text); }
            }
        }
        Text {text: root.text; }
    }


    export component App inherits Window {
        in property <int> value: 0;
        GridLayout {
            padding: 10px;
            spacing: 10px;
            Text { text: value; colspan: 3;}
            Row {
                Button { text: "1"; }
                Button { text: "2"; }
                Button { text: "3"; }
                Button { text: "+"; background: yellow; }
            }
            Row {
                Button { text: "4"; }
                Button { text: "5"; }
                Button { text: "6"; }
                Button { text: "-"; background: yellow; }
            }
            Row {
                Button { text: "7"; }
                Button { text: "8"; }
                Button { text: "9"; }
                Button { text: "x"; background: yellow; }
            }
            Row {
                Button { text: "0"; }
                Button { text: "="; col: 2; background: green; }
                Button { text: "/"; background: yellow; }
            }
        }
    }
}

#[derive(Debug, Default)]
struct CalcState {
    prev_value: i32,
    current_value: i32,
    operator: slint::SharedString,
}

fn main() {
    let app = App::new().unwrap();
    let weak = app.as_weak();
    let state = Rc::new(RefCell::new(CalcState::default()));

    app.global::<CalcLogic>().on_button_pressed(move |value| {
        let app = weak.unwrap();
        let mut state = state.borrow_mut();
        if let Ok(val) = value.parse::<i32>() {
            state.current_value *= 10;
            state.current_value += val;
            app.set_value(state.current_value);
            return;
        }
        if value.as_str() == "=" {
            let result = match state.operator.as_str() {
                "+" => state.prev_value + state.current_value,
                "-" => state.prev_value - state.current_value,
                "x" => state.prev_value * state.current_value,
                "/" => state.prev_value / state.current_value,
                _ => return,
            };
            app.set_value(result);
            state.prev_value = result;
            state.operator = Default::default();
        } else {
            state.operator = value.clone();
            state.prev_value = state.current_value;
            state.current_value = 0;
        }
    });
    app.run().unwrap();
}
