import {mkdirSync,writeFileSync} from 'node:fs';
// A native ICO bitmap: mint plus/minus mark on a dark square.
const size=32,bitmap=Buffer.alloc(40+size*size*4+size*4);bitmap.writeUInt32LE(40,0);bitmap.writeInt32LE(size,4);bitmap.writeInt32LE(size*2,8);bitmap.writeUInt16LE(1,12);bitmap.writeUInt16LE(32,14);bitmap.writeUInt32LE(size*size*4,20);
for(let y=0;y<size;y++)for(let x=0;x<size;x++){const mark=(x>=8&&x<24&&((y>=11&&y<14)||(y>=22&&y<25)))||(x>=14&&x<18&&y>=6&&y<19);const pos=40+((size-1-y)*size+x)*4;bitmap.set(mark?[173,214,104,255]:[28,22,18,255],pos);}
const header=Buffer.alloc(22);header.writeUInt16LE(1,2);header.writeUInt16LE(1,4);header[6]=size;header[7]=size;header.writeUInt16LE(1,10);header.writeUInt16LE(32,12);header.writeUInt32LE(bitmap.length,14);header.writeUInt32LE(22,18);mkdirSync('src-tauri/icons',{recursive:true});writeFileSync('src-tauri/icons/icon.ico',Buffer.concat([header,bitmap]));
