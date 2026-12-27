# Record and protocol emission on six 50k projects

The [generated projects](generated-project/README.md) use seed 42 and the 50k line target. Each cell below gives **shadow-cljs / Blood before / Blood after**. Percentages compare the last number to shadow-cljs. Lower is better. The baseline is `47b587ebb`. Both compilers used `release bench` with advanced optimizations. The host was a virtual Apple M3 Ultra running macOS 15.7.3 and Node 26.12.1 with shadow-cljs 3.5.3.

## Output bytes

| Profile | Raw | gzip-6 | gzip-9 | Brotli-11 |
| --- | ---: | ---: | ---: | ---: |
| engine-datascript | 788860 / 864317 / 719150 (-8.84%) | 175596 / 197756 / 174662 (-0.53%) | 173734 / 196087 / 173033 (-0.40%) | 126758 / 148495 / 135203 (+6.66%) |
| compute-maxxer | 747543 / 812226 / 667513 (-10.71%) | 161680 / 182283 / 158115 (-2.20%) | 159867 / 180671 / 156480 (-2.12%) | 116847 / 136350 / 122512 (+4.85%) |
| proto-maxxer | 1012389 / 1039138 / 835222 (-17.50%) | 240324 / 250937 / 218220 (-9.20%) | 237764 / 248879 / 216225 (-9.06%) | 173123 / 186598 / 168059 (-2.93%) |
| calibrated | 1145890 / 1081005 / 908571 (-20.71%) | 283258 / 271258 / 241131 (-14.87%) | 280198 / 269063 / 238722 (-14.80%) | 204887 / 202376 / 184759 (-9.82%) |
| data-vegan | 912221 / 939780 / 786687 (-13.76%) | 198925 / 213119 / 187979 (-5.50%) | 196667 / 211217 / 185880 (-5.48%) | 142229 / 158019 / 143698 (+1.03%) |
| macro-maxxer | 1087899 / 1005092 / 861112 (-20.85%) | 249571 / 243768 / 218791 (-12.33%) | 245778 / 241727 / 216534 (-11.90%) | 174332 / 180166 / 165971 (-4.80%) |

## Bare load in milliseconds

| Profile | Parse | Top-level execution | Total |
| --- | ---: | ---: | ---: |
| engine-datascript | 13.398 / 15.270 / 13.764 (+2.73%) | 1.919 / 5.656 / 5.170 (+169.41%) | 15.316 / 20.935 / 18.934 (+23.62%) |
| compute-maxxer | 12.613 / 14.056 / 12.786 (+1.37%) | 1.784 / 5.466 / 4.917 (+175.62%) | 14.481 / 19.492 / 17.703 (+22.25%) |
| proto-maxxer | 16.867 / 18.314 / 16.206 (-3.92%) | 2.372 / 6.714 / 6.849 (+188.74%) | 19.264 / 25.029 / 23.082 (+19.82%) |
| calibrated | 19.088 / 20.206 / 18.131 (-5.01%) | 5.829 / 10.469 / 9.045 (+55.17%) | 24.916 / 30.834 / 27.176 (+9.07%) |
| data-vegan | 15.112 / 16.955 / 15.412 (+1.99%) | 2.093 / 5.765 / 5.106 (+143.96%) | 17.205 / 22.833 / 20.518 (+19.26%) |
| macro-maxxer | 17.968 / 18.282 / 16.889 (-6.01%) | 6.352 / 9.630 / 9.329 (+46.87%) | 24.320 / 27.874 / 26.276 (+8.04%) |

## Command time in milliseconds

| Profile | 1 iteration | 20 iterations | Per additional iteration |
| --- | ---: | ---: | ---: |
| engine-datascript | 105.562 / 113.270 / 113.260 (+7.29%) | 221.640 / 228.508 / 217.482 (-1.88%) | 6.072 / 5.970 / 5.358 (-11.76%) |
| compute-maxxer | 98.758 / 109.028 / 106.087 (+7.42%) | 210.591 / 208.886 / 203.505 (-3.36%) | 5.929 / 5.256 / 5.127 (-13.53%) |
| proto-maxxer | 104.872 / 116.189 / 111.854 (+6.66%) | 223.742 / 223.326 / 216.269 (-3.34%) | 6.290 / 5.553 / 5.496 (-12.62%) |
| calibrated | 137.798 / 145.998 / 143.452 (+4.10%) | 334.240 / 322.790 / 320.488 (-4.11%) | 10.318 / 9.299 / 9.289 (-9.97%) |
| data-vegan | 116.779 / 126.974 / 122.555 (+4.95%) | 284.042 / 278.724 / 274.610 (-3.32%) | 8.803 / 8.103 / 8.003 (-9.09%) |
| macro-maxxer | 123.230 / 129.036 / 127.708 (+3.63%) | 264.964 / 260.271 / 252.459 (-4.72%) | 7.484 / 6.780 / 6.814 (-8.95%) |

Compression used Node zlib on the complete output file. Each timing is the median of three runs in fresh Node processes, reversing compiler and iteration order on alternate runs. For bare load, a `vm.Script` compiled and ran the bundle with the ESM export prefix or shadow's final main call removed. Each total is the median of the paired sums. Wall time includes process startup and main. Blood used a small ESM runner importing the bundle as `.mjs`. Additional iteration cost is the median of the paired differences divided by 19. Small timing differences are sensitive to host load.

## Verification and startup work

Both outputs matched `bb oracle.bb 42 3` and `bb oracle.bb 42 20` and passed `bb check-waste.bb --strict`. Blood releases with one and eight jobs compared byte for byte. Counts below instrument only `Object.defineProperty` during module load in a separate VM context.

| Profile | Calls before | Calls after | Oracle 3 | Oracle 20 | SHA-256 for both job counts |
| --- | ---: | ---: | ---: | ---: | ---: |
| engine-datascript | 4283 | 930 | 447787 | 203978 | `42f217e3feb6a0638323395772beb14e3147840c66be76a22d11d49bf64466d5` |
| compute-maxxer | 4057 | 845 | 854831 | 728314 | `896a180b823e148b332f51789cfed8a7b615d17cbf1d727f2faa4fa7e4afba3b` |
| proto-maxxer | 5569 | 1068 | 136946 | 358780 | `9034b31add8da133112b22b7a46eee09e6d49d5790a1bfee50423fbf6909f45d` |
| calibrated | 3964 | 783 | 819229 | 819229 | `94109a74cb46c88c8b02a9739af3cb68d05099347c339705e69b4f578a4dc8f0` |
| data-vegan | 4017 | 1053 | 442873 | 630058 | `5951da2ec6a8d2eec2544e89beb9c4c2c4c6bac6ed1826cad63e7ba77c2ad2a6` |
| macro-maxxer | 3705 | 853 | 638696 | 228305 | `369992fb392c2de0eacda7722680f8782042bc43072507eef76e47b47854870b` |

## Four-profile emission comparison

This separate run alternated all three emitter variants. Each cell gives **gzip-9 bytes / Brotli-11 bytes / milliseconds per additional iteration**. One alternative emits inline dispatchers for every direct method. The other inlines equality, lookup and association on ordinary records while sharing hash. The selected version shares those defaults and uses one runtime dispatcher for fixed multi-arity methods through arity three. Single-arity and wider methods retain direct calls.

| Profile | Inline dispatch | Inline record methods | Selected |
| --- | ---: | ---: | ---: |
| engine-datascript | 174141 / 135596 / 5.512 | 186351 / 143427 / 5.626 | 173033 / 135203 / 5.309 |
| compute-maxxer | 157437 / 122721 / 5.074 | 170625 / 130980 / 4.983 | 156480 / 122512 / 5.153 |
| proto-maxxer | 218270 / 168996 / 5.408 | 233544 / 178795 / 5.455 | 216225 / 168059 / 5.468 |
| calibrated | 239927 / 185073 / 9.148 | 257376 / 195976 / 9.102 | 238722 / 184759 / 9.222 |

## Remaining gaps

The selected bundles beat shadow-cljs on both gzip levels and all six steady-state measurements. At Brotli quality 11, engine-datascript still needs to shed 8,445 bytes, compute-maxxer 5,665 bytes and data-vegan 1,469 bytes to tie shadow-cljs. Reducing the runtime key would change its documented eight-character format. Public type constructors and record field names remain observable through JavaScript interop.

Bare load improved on every profile. Top-level execution still took 1.47 to 2.89 times as long as shadow-cljs. On proto-maxxer its median rose from 6.714 to 6.849 ms even as the number of descriptor calls dropped from 5,569 to 1,068. Parsing the smaller bundle accounted for that profile's overall load improvement.
