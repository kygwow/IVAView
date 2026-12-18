"""Generate local MATLAB-compatible v7.3 and Level 5 regression fixtures."""
from pathlib import Path
import h5py, hdf5storage, numpy as np
from scipy.io import savemat
out = Path(__file__).resolve().parents[1]/"target"/"mat-fixtures"
out.mkdir(parents=True,exist_ok=True)
z = np.arange(120).reshape((2,3,4,5),order="F") + 3 - 4j
cells=np.empty((1,2),dtype=object)
cells[0,0]=np.array([[1.,2.],[3.,4.]])
cells[0,1]={"field":z}
data={"a":z, "single":z.astype("complex64"), "cells":cells, "metadata":{"source":{"NA":np.arange(158).reshape((2,79))},"name":"FPM"}, "exact":np.array([[2**63+1,2**63+2]],dtype="uint64")}
hdf5storage.savemat(str(out/"z73.mat"),data,format="7.3",store_python_metadata=False,truncate_existing=True)
savemat(out/"z5.mat",data,do_compression=True)
with h5py.File(out/"large.mat","w",userblock_size=512) as f:
    ds=f.create_dataset("data",shape=(4096,512,512),dtype="<f8",chunks=(1,128,128),compression="gzip",shuffle=True)
    ds.attrs["MATLAB_class"]=np.bytes_("double")
    ds[0]=np.arange(512*512).reshape(512,512)
    ds[4095,15,7]=123.25
with (out/"large.mat").open("r+b") as f:
    f.write((out/"z73.mat").read_bytes()[:128])
with h5py.File(out/"z73.mat","r") as f:
    f.visititems(lambda k,v: print(k,getattr(v,"shape",""),getattr(v,"dtype",""),v.attrs.get("MATLAB_class")))
