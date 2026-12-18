struct Params {
    origin: vec2f, scale: f32, mode: f32,
    low: f32, high: f32, gamma: f32, kind: f32,
    palette: f32, srgb: f32, pad: vec2f,
    gain: vec4f,
}
@group(0) @binding(0) var image: texture_2d<u32>;
@group(0) @binding(1) var<uniform> p: Params;

@vertex fn vs(@builtin(vertex_index) i:u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u)*4.-1., f32(i & 2u)*2.-1., 0., 1.);
}
fn read_pixel(xy:vec2i) -> vec4f {
    let v=textureLoad(image,xy,0);
    if p.kind==4. {return bitcast<vec4f>(v);}
    if p.kind==3. {return vec4f(vec3f(v.rgb),f32(v.a)/65535.);}
    if p.kind==2. {return vec4f(vec3f(v.rgb),f32(v.a)/255.);}
    if p.kind==1. {return vec4f(vec3f(bitcast<f32>(v.x)),1.);}
    return vec4f(vec3f(f32(v.x)),1.);
}
fn weight(d:f32)->f32 {
    let x=abs(d);
    if p.mode==1. {return max(0.,1.-x);}
    if p.mode==2. {
        if x<1. {return (1.5*x-2.5)*x*x+1.;}
        return ((-0.5*x+2.5)*x-4.)*x+2.;
    }
    if p.mode==3. {
        if x<0.5 {return 0.75-x*x;}
        return 0.5*(1.5-x)*(1.5-x);
    }
    if x<0.00001 {return 1.;}
    let a=x*3.14159265;
    return 3.*sin(a)*sin(a/3.)/(a*a);
}
fn filtered(pos:vec2f,size:vec2i)->vec4f{
    if p.mode==0. {return read_pixel(clamp(vec2i(pos),vec2i(0),size-1));}
    let center=clamp(pos-0.5,vec2f(0.),vec2f(size-1));
    let pitch=vec2f(p.scale,p.gain.w);
    let factor=clamp(select(pitch,pitch.yx,(u32(p.pad.x)&1u)!=0u),vec2f(0.33333334),vec2f(1.));
    let radius=select(select(select(3.,1.5,p.mode==3.),2.,p.mode==2.),1.,p.mode==1.) * (vec2f(1.)/factor);
    let start=max(vec2i(0),vec2i(floor(center-radius))+1);
    let end=min(size,vec2i(ceil(center+radius)));
    var total=vec4f(0.);
    var norm=0.;
    for(var y=start.y;y<end.y;y++){
        let wy=weight((f32(y)-center.y)*factor.y);
        for(var x=start.x;x<end.x;x++){
            let w=wy*weight((f32(x)-center.x)*factor.x);
            if abs(w)>0.0000001 {
                var sample=read_pixel(vec2i(x,y));
                // Filter premultiplied color so invisible RGB cannot bleed across edges.
                if p.kind>=2. {sample=vec4f(sample.rgb*sample.a,sample.a);}
                total+=w*sample;
                norm+=w;
            }
        }
    }
    if p.kind>=2. {
        if total.a<=0.000001 {return vec4f(0.);}
        return vec4f(total.rgb/total.a,total.a/norm);
    }
    return total/norm;
}
@fragment fn fs(@builtin(position) screen:vec4f)->@location(0) vec4f {
    var pos=(screen.xy-p.origin)/vec2f(p.scale,p.gain.w);
    let size=vec2i(textureDimensions(image));
    let flags=u32(p.pad.x);
    let rot=flags&3u;
    let dims=select(vec2f(size),vec2f(size.yx),(rot&1u)!=0u);
    if (flags&4u)!=0u {pos.x=dims.x-pos.x;}
    if (flags&8u)!=0u {pos.y=dims.y-pos.y;}
    if rot==1u {pos=vec2f(pos.y,f32(size.y)-pos.x);}
    if rot==2u {pos=vec2f(size)-pos;}
    if rot==3u {pos=vec2f(f32(size.x)-pos.y,pos.x);}
    let bg=vec3f(0.047,0.059,0.082);
    var color=bg;
    if all(pos>=vec2f(0.)) && all(pos<vec2f(size)){
        let v=filtered(pos,size);
        var c=pow(clamp((v.rgb-p.low)/(p.high-p.low),vec3f(0.),vec3f(1.)),vec3f(1./p.gamma));
        if p.palette==1. { c=vec3f(1.)-c; }
        if p.palette==2. { c=clamp(3.*c.r-vec3f(0.,1.,2.),vec3f(0.),vec3f(1.)); }
        if p.palette==3. { c=vec3f(0.,c.r,c.r*0.45); }
        if p.palette==4. {
            let t=c.r*4.;
            let a=vec3f(0.16,0.10,0.50);
            let b=vec3f(0.19,0.36,0.94);
            let d=vec3f(0.07,0.66,0.79);
            let e=vec3f(0.47,0.79,0.43);
            let f=vec3f(1.,0.92,0.18);
            if t<1. {c=mix(a,b,t);} else if t<2. {c=mix(b,d,t-1.);} else if t<3. {c=mix(d,e,t-2.);} else {c=mix(e,f,t-3.);}
        }
        if p.kind>=2. { c=clamp(c*p.gain.rgb,vec3f(0.),vec3f(1.)); }
        if p.pad.y!=0. && any(read_pixel(vec2i(pos)).rgb>=vec3f(p.high)){c=vec3f(1.,0.,0.);}
        color=c;
        if v.a<1. {
            // Screen-space squares stay the same size at every zoom level.
            let mode=flags>>4u;
            let tile=vec2u(screen.xy)/12u;
            let gray=select(232.,188.,((tile.x^tile.y)&1u)!=0u)/255.;
            let backdrop=select(select(0.,1.,mode==2u),gray,mode==0u);
            color=mix(vec3f(backdrop),c,clamp(v.a,0.,1.));
        }
    }
    if p.srgb>0. {
        color=select(pow((color+0.055)/1.055,vec3f(2.4)),color/12.92,color<=vec3f(0.04045));
    }
    return vec4f(color,1.);
}
