"""Declare Finder Open With support without setting user defaults."""
import plistlib
import sys
from pathlib import Path

path = Path(sys.argv[1])
info = plistlib.loads(path.read_bytes())
types = info["CFBundleDocumentTypes"]
types[0]["LSItemContentTypes"].extend([
    "public.camera-raw-image", "com.adobe.photoshop-image", "public.svg-image",
    "public.heic", "public.heif", "public.avif", "public.jpeg-xl", "com.ilm.openexr-image",
])
arrays = {
    "com.mathworks.matlab.mat": ["mat"],
    "org.numpy.npy": ["npy"],
    "org.numpy.npz": ["npz"],
    "org.hdfgroup.hdf5": ["h5", "hdf5", "hdf"],
}
info["UTImportedTypeDeclarations"] = [
    {"UTTypeIdentifier": name, "UTTypeConformsTo": ["public.data"],
     "UTTypeTagSpecification": {"public.filename-extension": extensions}}
    for name, extensions in arrays.items()
]
types.append({
    "CFBundleTypeName": "Scientific arrays",
    "CFBundleTypeRole": "Viewer",
    "LSHandlerRank": "Alternate",
    "LSItemContentTypes": [*arrays, "public.comma-separated-values-text",
                           "public.tab-separated-values-text"],
})
path.write_bytes(plistlib.dumps(info))
