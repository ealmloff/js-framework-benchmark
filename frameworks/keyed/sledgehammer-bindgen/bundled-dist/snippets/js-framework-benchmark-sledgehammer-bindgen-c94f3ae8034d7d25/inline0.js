
            
            
            export class RawChannel  {
                constructor(r) {
                    
                    this.d=r;
                    this.m = null;
                    this.p = null;
                    this.ls = null;
                    this.t = null;
                    this.op = null;
                    this.e = null;
                    this.z = null;
                    this.metaflags = null;
                    this.u16buf=null;this.u16bufp=null;this.u32buf=null;this.u32bufp=null;this.u8buf=null;this.u8bufp=null;this.s = "";this.lsp = null;this.sp = null;this.sl = null;this.c = new TextDecoder();
                }

                update_memory(b){
                    this.m=new DataView(b.buffer)
                }

                run(){
                    this.metaflags=this.m.getUint32(this.d,true);
                    if((this.metaflags>>>6)&1){
                        this.ls=this.m.getUint32(this.d+6*4,true);
                    }
                    this.p=this.ls;
                    if ((this.metaflags>>>3)&1){
                this.t = this.m.getUint32(this.d+3*4,true);
                this.u16buf=new Uint16Array(this.m.buffer,this.t,((this.m.buffer.byteLength-this.t)-(this.m.buffer.byteLength-this.t)%2)/2);
            }
            this.u16bufp=0;if ((this.metaflags>>>4)&1){
                this.t = this.m.getUint32(this.d+4*4,true);
                this.u32buf=new Uint32Array(this.m.buffer,this.t,((this.m.buffer.byteLength-this.t)-(this.m.buffer.byteLength-this.t)%4)/4);
            }
            this.u32bufp=0;if ((this.metaflags>>>5)&1){
                this.t = this.m.getUint32(this.d+5*4,true);
                this.u8buf=new Uint8Array(this.m.buffer,this.t,((this.m.buffer.byteLength-this.t)-(this.m.buffer.byteLength-this.t)%1)/1);
            }
            this.u8bufp=0;if (this.metaflags&1){
                this.lsp = this.m.getUint32(this.d+1*4,true);
            }
            if ((this.metaflags>>>2)&1) {
                this.sl = this.m.getUint32(this.d+2*4,true);
                if ((this.metaflags>>>1)&1) {
                    this.sp = this.lsp;
                    this.s = "";
                    this.e = this.sp + ((this.sl / 4) | 0) * 4;
                    while (this.sp < this.e) {
                        this.t = this.m.getUint32(this.sp, true);
                        this.s += String.fromCharCode(
                            this.t & 255,
                            (this.t & 65280) >> 8,
                            (this.t & 16711680) >> 16,
                            this.t >> 24
                        );
                        this.sp += 4;
                    }
                    while (this.sp < this.lsp + this.sl) {
                        this.s += String.fromCharCode(this.m.getUint8(this.sp++));
                    }
                } else {
                    let buffer = new Uint8Array(this.m.buffer, this.lsp, this.sl);
                    // If the wasm buffer is a shared array buffer, we need to copy the data out before decoding https://github.com/DioxusLabs/dioxus/issues/2589
                    // Note: We intentionally don't use instanceof here because SharedArrayBuffer can be created even when SharedArrayBuffer is not defined...
                    if (this.m.buffer.constructor.name === "SharedArrayBuffer") {
                        let arrayBuffer = new ArrayBuffer(this.sl);
                        new Uint8Array(arrayBuffer).set(buffer);
                        buffer = arrayBuffer;
                    }
                    this.s = this.c.decode(buffer);
                }
            }
            this.sp=0;
                    for(;;){
                        this.op=this.m.getUint32(this.p,true);
                        this.p+=4;
                        this.z=0;
                        while(this.z++<8){
                            switch(this.op&15){
                                case 0:const tpl=document.createElement('tr');tpl.innerHTML=`<td class='col-md-1'></td><td class='col-md-4'><a class='lbl'></a></td><td class='col-md-1'><a class='remove'><span class='remove glyphicon glyphicon-remove' aria-hidden='true'></span></a></td><td class='col-md-6'></td>`;this.row_template=tpl;this.nodes=[document.getElementById('tbody')];this.selected=null;break;case 1:const r=this.row_template.cloneNode(true);r.firstChild.textContent=this.u32buf[this.u32bufp++];r.firstChild.nextSibling.firstChild.textContent=this.s.substring(this.sp,this.sp+=this.u8buf[this.u8bufp++]);r.setAttribute('data-id',this.u32buf[this.u32bufp++]);this.nodes[this.u16buf[this.u16bufp++]]=r;break;case 2:this.nodes[0].appendChild(this.nodes[this.u16buf[this.u16bufp++]]);break;case 3:this.nodes[this.u16buf[this.u16bufp++]].firstChild.nextSibling.firstChild.textContent=this.s.substring(this.sp,this.sp+=this.u32buf[this.u32bufp++]);break;case 4:this.nodes[this.u16buf[this.u16bufp++]].remove();this.nodes[this.u16buf[this.u16bufp++]]=null;break;case 5:this.nodes[0].textContent='';this.selected=null;break;case 6:if(this.selected!==null){this.selected.className='';}this.selected=this.nodes[this.u16buf[this.u16bufp++]];this.selected.className='danger';break;case 7:if(this.selected!==null){this.selected.className='';this.selected=null;}break;case 8:const tb=this.nodes[0];const a=this.nodes[this.u16buf[this.u16bufp++]];const c=this.nodes[this.u16buf[this.u16bufp++]];const b=a.nextSibling;const d=c.nextSibling;tb.insertBefore(c,b);tb.insertBefore(a,d);break;case 9:return true;
                            }
                            this.op>>>=4;
                        }
                    }
                }

                run_from_bytes(bytes){
                    this.d = 0;
                    this.update_memory(new Uint8Array(bytes))
                    this.run()
                }
            }