const PROGRAM="9wjbivekuFVQnaYC6cGhrJRfBip42gRo16bc6ZqXjUqF";
function makeBoc(w3){
const {PublicKey:PK,TransactionInstruction:Ix,SystemProgram:Sys}=w3,P=new PK(PROGRAM);
const TOKEN=new PK("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),ATA=new PK("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
const enc=s=>new TextEncoder().encode(s);
const u64=n=>{const b=new Uint8Array(8);new DataView(b.buffer).setBigUint64(0,BigInt(n),true);return b};
const pda=(s,p=P)=>PK.findProgramAddressSync(s,p)[0];
async function ix(name,args,keys){const h=new Uint8Array(await crypto.subtle.digest("SHA-256",enc("global:"+name))).slice(0,8);
 const data=new Uint8Array(8+args.length*8);data.set(h);args.forEach((a,i)=>data.set(u64(a),8+i*8));
 return new Ix({programId:P,data:typeof Buffer>"u"?w3.Buffer?.from(data)??data:Buffer.from(data),keys:keys.map(([pubkey,f=""])=>({pubkey,isSigner:f.includes("s"),isWritable:f.includes("w")}))})}
const config=pda([enc("config")]),vessel=i=>pda([enc("vessel"),u64(i)]),report=(i,v)=>pda([enc("report"),vessel(i).toBytes(),u64(v)]);
const ata=(o,m)=>pda([o.toBytes(),TOKEN.toBytes(),m.toBytes()],ATA);
const makeAta=(me,o,m)=>new Ix({programId:ATA,data:typeof Buffer>"u"?new Uint8Array([1]):Buffer.from([1]),keys:[[me,1,1],[ata(o,m),0,1],[o],[m],[Sys.programId],[TOKEN]].map(([pubkey,s,w])=>({pubkey,isSigner:!!s,isWritable:!!w}))});
return {config,vessel,report,ata,
 initialize:(me,mint)=>ix("initialize",[],[[config,"w"],[mint,"sw"],[me,"sw"],[TOKEN],[Sys.programId]]),
 register:(me,i)=>ix("register_vessel",[i],[[vessel(i),"w"],[me,"sw"],[Sys.programId]]),
 submit:(me,i,v,t)=>ix("submit_capture_report",[v,t],[[vessel(i)],[report(i,v),"w"],[me,"sw"],[Sys.programId]]),
 verify:async(me,owner,i,v,m)=>[makeAta(me,owner,m),await ix("verify_and_mint",[],[[config],[me,"s"],[vessel(i)],[report(i,v),"w"],[m,"w"],[ata(owner,m),"w"],[TOKEN]])],
 retire:(me,m,t)=>ix("retire_credits",[BigInt(t)*1000n],[[config],[m,"w"],[ata(me,m),"w"],[me,"s"],[TOKEN]])};
}
if(typeof module<"u")module.exports=makeBoc;
