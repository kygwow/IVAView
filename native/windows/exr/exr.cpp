#include "../still_api.h"
#include <OpenEXR/ImfInputFile.h>
#include <OpenEXR/ImfHeader.h>
#include <OpenEXR/ImfFrameBuffer.h>
#include <OpenEXR/ImfChannelList.h>
#include <OpenEXR/ImfStdIO.h>
#include <OpenEXR/ImfPartType.h>
#include <fstream>
#include <filesystem>
#include <vector>
#include <algorithm>
#include <cmath>

IVA_STILL {
    try {
        namespace Imf=OPENEXR_IMF_NAMESPACE;
        std::ifstream input(std::filesystem::path(path),std::ios::binary);
        if(!input)return false;
        Imf::StdIFStream stream(input,"IVA.exr");
        Imf::InputFile file(stream);
        const auto& head=file.header();
        if(head.hasType() && Imf::isDeepData(head.type()))return false;
        const auto& box=head.dataWindow();
        int64_t w=int64_t(box.max.x)-box.min.x+1,h=int64_t(box.max.y)-box.min.y+1;
        if(w<=0 || h<=0 || w>1000000 || h>1000000 || w*h>100000000)return false;
        const auto& list=head.channels();
        auto has=[&](const std::string& name){
            auto ch=list.findChannel(name);
            return ch && ch->xSampling==1 && ch->ySampling==1;
        };
        auto rgb=[&](const std::string& prefix){
            return has(prefix+"R") && has(prefix+"G") && has(prefix+"B");
        };
        std::string prefix,scalar;
        if(!rgb("")){
            for(auto it=list.begin();it!=list.end();++it){
                std::string key=it.name();
                if(key.size()>2 && key.substr(key.size()-2)==".R" && rgb(key.substr(0,key.size()-1))){
                    prefix=key.substr(0,key.size()-1);
                    break;
                }
            }
            if(prefix.empty()){
                if(has("Y"))scalar="Y";
                else if(has("Z"))scalar="Z";
                else for(auto it=list.begin();it!=list.end();++it)
                    if(has(it.name())){scalar=it.name();break;}
                if(scalar.empty())return false;
            }
        }
        int channels=scalar.empty()?3:1;
        bool alpha=has(prefix+"A") && (scalar.empty() || scalar=="Y");
        if(!out->allocate(out,unsigned(w),unsigned(h),channels,32,alpha))return false;
        Imf::FrameBuffer fb;
        for(int i=0;i<channels;i++){
            auto name=channels==3?prefix+"RGB"[i]:scalar;
            fb.insert(name,Imf::Slice::Make(Imf::FLOAT,out->linear+i,box,channels*sizeof(float),w*channels*sizeof(float)));
        }
        std::vector<float> opacity;
        if(alpha){
            opacity.resize(w*h);
            fb.insert(prefix+"A",Imf::Slice::Make(Imf::FLOAT,opacity.data(),box));
        }
        file.setFrameBuffer(fb);
        file.readPixels(box.min.y,box.max.y);
        // EXR normally stores associated color. The viewer composites straight color.
        for(size_t i=0;i<opacity.size();i++){
            float a=std::isfinite(opacity[i])?std::clamp(opacity[i],0.f,1.f):0.f;
            out->alpha[i]=uint8_t(a*255+.5f);
            if(a>0 && a<1)for(int c=0;c<channels;c++)out->linear[i*channels+c]/=a;
        }
        return true;
    }catch(...){return false;}
}
