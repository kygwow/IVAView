// Read only the PSD v1 merged image; skip layer data, embedded objects and actions.
#include "still_api.h"
#include <zlib.h>
#include <algorithm>
#include <cmath>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <stdexcept>
#include <vector>

namespace {
using Bytes=std::vector<uint8_t>;
void check(bool ok){if(!ok)throw std::runtime_error("Invalid PSD");}
unsigned word(const uint8_t* p){return (unsigned(p[0])<<8)|p[1];}

struct Reader {
    std::ifstream file;
    uint64_t left;
    explicit Reader(const wchar_t* path):file(std::filesystem::path(path),std::ios::binary|std::ios::ate){
        auto n=file.tellg();check(n>=26);left=n;file.seekg(0);
    }
    void read(void* p,size_t n){
        check(n<=left && bool(file.read(static_cast<char*>(p),n)));left-=n;
    }
    void skip(size_t n){
        check(n<=left && bool(file.seekg(n,std::ios::cur)));left-=n;
    }
    unsigned number(int size=2){
        uint8_t buf[4];read(buf,size);unsigned v=0;
        for(int i=0;i<size;i++)v=(v<<8)|buf[i];
        return v;
    }
    void resources(){
        auto length=number(4);check(length<=left);
        auto end=left-length;
        while(left>end){
            check(number(4)==0x3842494d); // 8BIM
            auto id=number(),n=number(1);
            skip(n+1-(n%2));
            auto bytes=number(4);
            size_t padded=size_t(bytes)+(bytes%2);
            check(left>=end && padded<=left-end);
            if(id==1057 && bytes>=5){
                skip(4);
                check(number(1)!=0); // VersionInfo: no real merged preview if false.
                padded-=5;
            }
            skip(padded);
        }
        check(left==end);
    }
};

void unpack(const Bytes& data,Bytes& line){
    size_t i=0,o=0;
    while(i<data.size()){
        int code=data[i++];
        if(code==128)continue;
        size_t run=code<128?code+1:257-code;
        check(run<=line.size()-o);
        if(code<128){
            check(run<=data.size()-i);
            memcpy(line.data()+o,data.data()+i,run);i+=run;
        }else{
            check(i<data.size());memset(line.data()+o,data[i++],run);
        }
        o+=run;
    }
    check(o==line.size());
}

void predict(Bytes& row,int depth,size_t width){
    if(depth==16){
        unsigned v=0;
        for(size_t i=0;i<row.size();i+=2){
            v=(v+word(&row[i]))&65535;
            row[i]=uint8_t(v>>8);row[i+1]=uint8_t(v);
        }
    }else{
        for(size_t i=1;i<row.size();i++)row[i]+=row[i-1];
        if(depth==32){
            auto planes=row;
            for(size_t i=0;i<width;i++)for(int k=0;k<4;k++)row[i*4+k]=planes[k*width+i];
        }
    }
}
}

IVA_STILL {
    try {
        Reader r(path);
        check(r.number(4)==0x38425053 && r.number()==1); // 8BPS
        r.skip(6);
        unsigned planes=r.number(),h=r.number(4),w=r.number(4),bits=r.number(),mode=r.number();
        check(w && h && w<=30000 && h<=30000 && uint64_t(w)*h<=100000000);
        check(bits==8 || bits==16 || bits==32);
        int base=mode==1?1:mode==3?3:mode==4?4:0;
        check(base && planes>=unsigned(base) && planes<=56 && !(mode==4 && bits==32));
        r.skip(r.number(4));r.resources();
        auto layers=r.number(4);
        bool transparent=false;
        if(layers>=6){
            auto records=r.number(4);
            check(records<=layers-4);
            transparent=records>=2 && (r.number()&0x8000);
            r.skip(layers-4-(records>=2?2:0));
        }else r.skip(layers);
        // Extra channels without a merged-transparency flag are saved selections.
        bool alpha=transparent && planes>unsigned(base);
        int channels=base==1?1:3;
        unsigned method=r.number();
        check(method<=3);
        size_t rowBytes=w*(bits/8),planeBytes=rowBytes*h;
        Bytes line(rowBytes),zip,packet;
        std::vector<unsigned> counts;
        if(method==0)check(r.left>=planeBytes*planes);
        if(method==1){
            counts.resize(planes*h);
            for(auto& n:counts)n=r.number();
        }
        if(method>=2){
            // Photoshop ZIP encodes the merged planes as a single zlib stream.
            check(planeBytes*planes<=512ull*1024*1024 && r.left<=512ull*1024*1024);
            Bytes data(r.left);r.read(data.data(),data.size());
            zip.resize(planeBytes*planes);
            uLongf n=uLongf(zip.size());
            check(uncompress(zip.data(),&n,data.data(),uLong(data.size()))==Z_OK && n==zip.size());
        }
        check(out->allocate(out,w,h,channels,bits,alpha));
        unsigned limit=bits==8?255:65535;
        for(int c=0;c<base+int(alpha);c++)for(unsigned y=0;y<h;y++){
            if(method==0)r.read(line.data(),line.size());
            else if(method==1){
                packet.resize(counts[c*h+y]);r.read(packet.data(),packet.size());
                unpack(packet,line);
            }else{
                memcpy(line.data(),zip.data()+c*planeBytes+y*rowBytes,rowBytes);
                if(method==3)predict(line,bits,w);
            }
            for(unsigned x=0;x<w;x++){
                size_t pos=size_t(y)*w+x;
                if(bits==32){
                    auto p=&line[4*x];uint32_t v=(word(p)<<16)|word(p+2);
                    float value;memcpy(&value,&v,4);
                    if(c==base)out->alpha[pos]=std::isfinite(value)?uint8_t(std::clamp(value,0.f,1.f)*255+.5f):0;
                    else out->linear[pos*channels+c]=value;
                }else{
                    unsigned value=bits==8?line[x]:word(&line[2*x]);
                    if(c==base)out->alpha[pos]=uint8_t((value*255+limit/2)/limit);
                    else if(c==3){ // Inverted CMYK, approximate without ICC transforms.
                        for(int k=0;k<3;k++)out->samples[3*pos+k]=uint16_t((out->samples[3*pos+k]*value+limit/2)/limit);
                    }else out->samples[pos*channels+c]=uint16_t(value);
                }
            }
        }
        // Undo the white matte used for merged RGB and gray transparency.
        if(alpha && mode!=4)for(size_t i=0;i<size_t(w)*h;i++){
            int a=out->alpha[i];if(a==0 || a==255)continue;
            for(int c=0;c<channels;c++){
                size_t index=i*channels+c;
                if(bits==32)out->linear[index]=1.f+(out->linear[index]-1.f)*255/a;
                else out->samples[index]=uint16_t(std::clamp(int(limit)+(int(out->samples[index])-int(limit))*255/a,0,int(limit)));
            }
        }
        return true;
    }catch(...){return false;}
}
