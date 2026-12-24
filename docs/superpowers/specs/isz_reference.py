import sys,struct,os
def mk(rep):
    lens=[]
    for b in rep: lens += [b&15]*((b>>4)+1)
    count=[0]*16
    for l in lens: count[l]+=1
    offs=[0]*16
    for i in range(1,16): offs[i]=offs[i-1]+count[i-1]
    sym=[0]*len(lens)
    for s,l in enumerate(lens):
        if l: sym[offs[l]]=s; offs[l]+=1
    return count,sym
LIT=mk([11,124,8,7,28,7,188,13,76,4,10,8,12,10,12,10,8,23,8,9,7,6,7,8,7,6,55,8,23,24,12,11,7,9,11,12,6,7,22,5,7,24,6,11,9,6,7,22,7,11,38,7,9,8,25,11,8,11,9,12,8,12,5,38,5,38,5,11,7,5,6,21,6,10,53,8,7,24,10,27,44,253,253,253,252,252,252,13,12,45,12,45,12,61,12,45,44,173])
LEN=mk([2,35,36,53,38,23]); DIST=mk([2,20,53,230,247,151,248])
BASE=[3,2,4,5,6,7,8,9,10,12,16,24,40,72,136,264]; EXTRA=[0,0,0,0,0,0,0,0,1,2,3,4,5,6,7,8]
def blast(src):
    pos=[2]; bitbuf=[0]; bitcnt=[0]
    lit,dic=src[0],src[1]
    def bits(n):
        v=bitbuf[0]; c=bitcnt[0]
        while c<n:
            v|=src[pos[0]]<<c; pos[0]+=1; c+=8
        bitbuf[0]=v>>n; bitcnt[0]=c-n
        return v&((1<<n)-1)
    def dec(h):
        count,sym=h; code=first=index=0
        for l in range(1,16):
            code|=bits(1)^1
            c=count[l]
            if code<first+c: return sym[index+code-first]
            index+=c; first+=c; first<<=1; code<<=1
        raise ValueError('code')
    out=bytearray()
    while True:
        if bits(1):
            s=dec(LEN); ln=BASE[s]+bits(EXTRA[s])
            if ln==519: break
            s=2 if ln==2 else dic
            d=(dec(DIST)<<s)+bits(s)+1
            for _ in range(ln): out.append(out[-d])
        else:
            out.append(dec(LIT) if lit else bits(8))
    return bytes(out)
z=open(sys.argv[1],'rb').read(); out=sys.argv[2] if len(sys.argv)>2 else None
nfiles=struct.unpack_from('<H',z,0x0c)[0]; toc=struct.unpack_from('<I',z,0x29)[0]; ndirs=struct.unpack_from('<H',z,0x31)[0]
p=toc; dirs=[]
for _ in range(ndirs):
    fc,cs,nl=struct.unpack_from('<HHH',z,p); dirs.append((z[p+6:p+6+nl].decode('latin1'),fc)); p+=cs
print(dirs)
off=255
for d,fc in dirs:
    for _ in range(fc):
        usz,csz,o=struct.unpack_from('<III',z,p+3); cs=struct.unpack_from('<H',z,p+0x17)[0]; nl=z[p+0x1d]; name=z[p+0x1e:p+0x1e+nl].decode('latin1')
        print(d,name,usz,csz,o)
        if out:
            data=blast(z[o:o+csz]); assert len(data)==usz,(len(data),usz)
            os.makedirs(os.path.join(out,d),exist_ok=True); open(os.path.join(out,d,name),'wb').write(data)
        p+=cs
