const w3=require("@solana/web3.js"),B=require("../site/boc.js")(w3);
(async()=>{const c=new w3.Connection("http://127.0.0.1:8899","confirmed"),me=w3.Keypair.generate(),m=w3.Keypair.generate(),k=me.publicKey;
await c.confirmTransaction(await c.requestAirdrop(k,5e9));
const send=(i,s=[])=>w3.sendAndConfirmTransaction(c,new w3.Transaction().add(...[i].flat()),[me,...s]);
await send(await B.initialize(k,m.publicKey),[m]);await send(await B.register(k,9999999));
await send(await B.submit(k,9999999,1,120));await send(await B.verify(k,k,9999999,1,m.publicKey));
await send(await B.retire(k,m.publicKey,50));
console.log("balance",(await c.getTokenAccountBalance(B.ata(k,m.publicKey))).value.uiAmount);
try{await send(await B.verify(k,k,9999999,1,m.publicKey));console.log("BAD double mint")}catch(e){console.log("double mint rejected")}
})().catch(e=>{console.error(e.message,e.logs);process.exit(1)});
