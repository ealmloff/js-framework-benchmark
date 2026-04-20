use js_sys::Math;
use sledgehammer_bindgen::bindgen;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, Event};

const ADJECTIVES: [&str; 25] = [
    "pretty",
    "large",
    "big",
    "small",
    "tall",
    "short",
    "long",
    "handsome",
    "plain",
    "quaint",
    "clean",
    "elegant",
    "easy",
    "angry",
    "crazy",
    "helpful",
    "mushy",
    "odd",
    "unsightly",
    "adorable",
    "important",
    "inexpensive",
    "cheap",
    "expensive",
    "fancy",
];

const COLOURS: [&str; 11] = [
    "red", "yellow", "blue", "green", "pink", "brown", "purple", "brown", "white", "black",
    "orange",
];

const NOUNS: [&str; 13] = [
    "table", "chair", "house", "bbq", "desk", "car", "pony", "cookie", "sandwich", "burger",
    "pizza", "mouse", "keyboard",
];

fn random(max: usize) -> usize {
    ((Math::random() * 1000.0) as usize) % max
}

#[bindgen]
mod js {
    struct Channel;

    fn setup() {
        "const tpl=document.createElement('tr');tpl.innerHTML=`<td class='col-md-1'></td><td class='col-md-4'><a class='lbl'></a></td><td class='col-md-1'><a class='remove'><span class='remove glyphicon glyphicon-remove' aria-hidden='true'></span></a></td><td class='col-md-6'></td>`;this.row_template=tpl;this.nodes=[document.getElementById('tbody')];this.selected=null;"
    }

    fn create_row(id: u16, data_id: u32, label: &str<u8>) {
        "const r=this.row_template.cloneNode(true);r.firstChild.textContent=$data_id$;r.firstChild.nextSibling.firstChild.textContent=$label$;r.setAttribute('data-id',$data_id$);this.nodes[$id$]=r;"
    }

    fn append_row(id: u16) {
        "this.nodes[0].appendChild(this.nodes[$id$]);"
    }

    fn set_label(id: u16, label: &str) {
        "this.nodes[$id$].firstChild.nextSibling.firstChild.textContent=$label$;"
    }

    fn remove_row(id: u16) {
        "this.nodes[$id$].remove();this.nodes[$id$]=null;"
    }

    fn clear_all() {
        "this.nodes[0].textContent='';this.selected=null;"
    }

    fn select_row(id: u16) {
        "if(this.selected!==null){this.selected.className='';}this.selected=this.nodes[$id$];this.selected.className='danger';"
    }

    fn unselect_row() {
        "if(this.selected!==null){this.selected.className='';this.selected=null;}"
    }

    fn swap_rows(id_a: u16, id_b: u16) {
        "const tb=this.nodes[0];const a=this.nodes[$id_a$];const c=this.nodes[$id_b$];const b=a.nextSibling;const d=c.nextSibling;tb.insertBefore(c,b);tb.insertBefore(a,d);"
    }
}

struct Row {
    id: u32,
    node_id: u16,
    label: String,
}

struct Main {
    channel: Channel,
    rows: Vec<Row>,
    last_id: u32,
    next_node_id: u16,
    free_node_ids: Vec<u16>,
}

impl Main {
    fn new() -> Self {
        let mut channel = Channel::default();
        channel.setup();
        channel.flush();
        Self {
            channel,
            rows: Vec::new(),
            last_id: 0,
            next_node_id: 1,
            free_node_ids: Vec::new(),
        }
    }

    fn alloc_node(&mut self) -> u16 {
        self.free_node_ids.pop().unwrap_or_else(|| {
            let id = self.next_node_id;
            self.next_node_id += 1;
            id
        })
    }

    fn append_rows(&mut self, count: usize) {
        self.rows.reserve(count);
        for _ in 0..count {
            self.last_id += 1;
            let data_id = self.last_id;
            let adjective = ADJECTIVES[random(ADJECTIVES.len())];
            let colour = COLOURS[random(COLOURS.len())];
            let noun = NOUNS[random(NOUNS.len())];
            let mut label =
                String::with_capacity(adjective.len() + colour.len() + noun.len() + 2);
            label.push_str(adjective);
            label.push(' ');
            label.push_str(colour);
            label.push(' ');
            label.push_str(noun);
            let node_id = self.alloc_node();
            self.channel.create_row(node_id, data_id, label.as_str());
            self.channel.append_row(node_id);
            self.rows.push(Row {
                id: data_id,
                node_id,
                label,
            });
        }
        self.channel.flush();
    }

    fn run(&mut self) {
        self.clear_state();
        self.channel.clear_all();
        self.append_rows(1000);
    }

    fn runlots(&mut self) {
        self.clear_state();
        self.channel.clear_all();
        self.append_rows(10000);
    }

    fn add(&mut self) {
        self.append_rows(1000);
    }

    fn update(&mut self) {
        let mut i = 0;
        let len = self.rows.len();
        while i < len {
            let row = &mut self.rows[i];
            row.label.push_str(" !!!");
            self.channel.set_label(row.node_id, row.label.as_str());
            i += 10;
        }
        self.channel.flush();
    }

    fn clear_state(&mut self) {
        self.rows.clear();
        self.free_node_ids.clear();
        self.next_node_id = 1;
    }

    fn clear(&mut self) {
        self.clear_state();
        self.channel.clear_all();
        self.channel.flush();
    }

    fn swaprows(&mut self) {
        if self.rows.len() <= 998 {
            return;
        }
        let a = self.rows[1].node_id;
        let b = self.rows[998].node_id;
        self.channel.swap_rows(a, b);
        self.rows.swap(1, 998);
        self.channel.flush();
    }

    fn select(&mut self, data_id: u32) {
        let Some(row) = self.rows.iter().find(|r| r.id == data_id) else {
            return;
        };
        self.channel.select_row(row.node_id);
        self.channel.flush();
    }

    fn delete(&mut self, data_id: u32) {
        let Some(pos) = self.rows.iter().position(|r| r.id == data_id) else {
            return;
        };
        let row = self.rows.remove(pos);
        self.channel.remove_row(row.node_id);
        self.free_node_ids.push(row.node_id);
        self.channel.flush();
    }
}

thread_local! {
    static STATE: RefCell<Option<Main>> = const { RefCell::new(None) };
}

fn get_parent_id(el: &Element) -> Option<u32> {
    let mut current = Some(el.clone());
    while let Some(e) = current {
        if e.tag_name() == "TR" {
            return e.get_attribute("data-id").and_then(|s| s.parse().ok());
        }
        current = e.parent_element();
    }
    None
}

fn handle_click(main: &mut Main, e: Event) {
    let Some(target) = e.target() else {
        return;
    };
    let el: Element = match target.dyn_into() {
        Ok(el) => el,
        Err(_) => return,
    };

    match el.id().as_str() {
        "add" => {
            e.prevent_default();
            main.add();
            return;
        }
        "run" => {
            e.prevent_default();
            main.run();
            return;
        }
        "update" => {
            e.prevent_default();
            main.update();
            return;
        }
        "runlots" => {
            e.prevent_default();
            main.runlots();
            return;
        }
        "clear" => {
            e.prevent_default();
            main.clear();
            return;
        }
        "swaprows" => {
            e.prevent_default();
            main.swaprows();
            return;
        }
        _ => {}
    }

    let class_list = el.class_list();
    if class_list.contains("remove") {
        e.prevent_default();
        if let Some(id) = get_parent_id(&el) {
            main.delete(id);
        }
    } else if class_list.contains("lbl") {
        e.prevent_default();
        if let Some(id) = get_parent_id(&el) {
            main.select(id);
        }
    }
}

#[wasm_bindgen(start)]
pub fn main_js() -> Result<(), JsValue> {
    STATE.with(|s| *s.borrow_mut() = Some(Main::new()));

    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    let main_el = document.get_element_by_id("main").unwrap();

    let onclick = Closure::<dyn FnMut(Event)>::new(|e: Event| {
        STATE.with(|s| {
            let mut m = s.borrow_mut();
            if let Some(main) = m.as_mut() {
                handle_click(main, e);
            }
        });
    });
    main_el.add_event_listener_with_callback("click", onclick.as_ref().unchecked_ref())?;
    onclick.forget();
    Ok(())
}
