
export class Interpreter {
    constructor() {
        const tpl = document.createElement("tr");
        tpl.innerHTML = "<td class='col-md-1'></td><td class='col-md-4'><a class='lbl'></a></td><td class='col-md-1'><a class='remove'><span class='remove glyphicon glyphicon-remove' aria-hidden='true'></span></a></td><td class='col-md-6'></td>";
        this.row_template = tpl;
        this.nodes = [document.getElementById("tbody")];
        this.selected = null;
    }
}
