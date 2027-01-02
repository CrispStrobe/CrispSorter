(function dartProgram(){function copyProperties(a,b){var t=Object.keys(a)
for(var s=0;s<t.length;s++){var r=t[s]
b[r]=a[r]}}function mixinPropertiesHard(a,b){var t=Object.keys(a)
for(var s=0;s<t.length;s++){var r=t[s]
if(!b.hasOwnProperty(r)){b[r]=a[r]}}}function mixinPropertiesEasy(a,b){Object.assign(b,a)}var z=function(){var t=function(){}
t.prototype={p:{}}
var s=new t()
if(!(Object.getPrototypeOf(s)&&Object.getPrototypeOf(s).p===t.prototype.p))return false
try{if(typeof navigator!="undefined"&&typeof navigator.userAgent=="string"&&navigator.userAgent.indexOf("Chrome/")>=0)return true
if(typeof version=="function"&&version.length==0){var r=version()
if(/^\d+\.\d+\.\d+\.\d+$/.test(r))return true}}catch(q){}return false}()
function inherit(a,b){a.prototype.constructor=a
a.prototype["$i"+a.name]=a
if(b!=null){if(z){Object.setPrototypeOf(a.prototype,b.prototype)
return}var t=Object.create(b.prototype)
copyProperties(a.prototype,t)
a.prototype=t}}function inheritMany(a,b){for(var t=0;t<b.length;t++){inherit(b[t],a)}}function mixinEasy(a,b){mixinPropertiesEasy(b.prototype,a.prototype)
a.prototype.constructor=a}function mixinHard(a,b){mixinPropertiesHard(b.prototype,a.prototype)
a.prototype.constructor=a}function lazy(a,b,c,d){var t=a
a[b]=t
a[c]=function(){if(a[b]===t){a[b]=d()}a[c]=function(){return this[b]}
return a[b]}}function lazyFinal(a,b,c,d){var t=a
a[b]=t
a[c]=function(){if(a[b]===t){var s=d()
if(a[b]!==t){A.uN(b)}a[b]=s}var r=a[b]
a[c]=function(){return r}
return r}}function makeConstList(a,b){if(b!=null)A.h(a,b)
a.$flags=7
return a}function convertToFastObject(a){function t(){}t.prototype=a
new t()
return a}function convertAllToFastObject(a){for(var t=0;t<a.length;++t){convertToFastObject(a[t])}}var y=0
function instanceTearOffGetter(a,b){var t=null
return a?function(c){if(t===null)t=A.mQ(b)
return new t(c,this)}:function(){if(t===null)t=A.mQ(b)
return new t(this,null)}}function staticTearOffGetter(a){var t=null
return function(){if(t===null)t=A.mQ(a).prototype
return t}}var x=0
function tearOffParameters(a,b,c,d,e,f,g,h,i,j){if(typeof h=="number"){h+=x}return{co:a,iS:b,iI:c,rC:d,dV:e,cs:f,fs:g,fT:h,aI:i||0,nDA:j}}function installStaticTearOff(a,b,c,d,e,f,g,h){var t=tearOffParameters(a,true,false,c,d,e,f,g,h,false)
var s=staticTearOffGetter(t)
a[b]=s}function installInstanceTearOff(a,b,c,d,e,f,g,h,i,j){c=!!c
var t=tearOffParameters(a,false,c,d,e,f,g,h,i,!!j)
var s=instanceTearOffGetter(c,t)
a[b]=s}function setOrUpdateInterceptorsByTag(a){var t=v.interceptorsByTag
if(!t){v.interceptorsByTag=a
return}copyProperties(a,t)}function setOrUpdateLeafTags(a){var t=v.leafTags
if(!t){v.leafTags=a
return}copyProperties(a,t)}function updateTypes(a){var t=v.types
var s=t.length
t.push.apply(t,a)
return s}function updateHolder(a,b){copyProperties(b,a)
return a}var hunkHelpers=function(){var t=function(a,b,c,d,e){return function(f,g,h,i){return installInstanceTearOff(f,g,a,b,c,d,[h],i,e,false)}},s=function(a,b,c,d){return function(e,f,g,h){return installStaticTearOff(e,f,a,b,c,[g],h,d)}}
return{inherit:inherit,inheritMany:inheritMany,mixin:mixinEasy,mixinHard:mixinHard,installStaticTearOff:installStaticTearOff,installInstanceTearOff:installInstanceTearOff,_instance_0u:t(0,0,null,["$0"],0),_instance_1u:t(0,1,null,["$1"],0),_instance_2u:t(0,2,null,["$2"],0),_instance_0i:t(1,0,null,["$0"],0),_instance_1i:t(1,1,null,["$1"],0),_instance_2i:t(1,2,null,["$2"],0),_static_0:s(0,null,["$0"],0),_static_1:s(1,null,["$1"],0),_static_2:s(2,null,["$2"],0),makeConstList:makeConstList,lazy:lazy,lazyFinal:lazyFinal,updateHolder:updateHolder,convertToFastObject:convertToFastObject,updateTypes:updateTypes,setOrUpdateInterceptorsByTag:setOrUpdateInterceptorsByTag,setOrUpdateLeafTags:setOrUpdateLeafTags}}()
function initializeDeferredHunk(a){x=v.types.length
a(hunkHelpers,v,w,$)}var J={
mW(a,b,c,d){return{i:a,p:b,e:c,x:d}},
lS(a){var t,s,r,q,p,o="_$dart_js",n=a[v.dispatchPropertyName]
if(n==null)if($.mS==null){A.ux()
n=a[v.dispatchPropertyName]}if(n!=null){t=n.p
if(!1===t)return n.i
if(!0===t)return a
s=Object.getPrototypeOf(a)
if(t===s)return n.i
if(n.e===s)throw A.b(A.nU("Return interceptor for "+A.E(t(a,n))))}r=a.constructor
if(r==null)q=null
else{p=$.jG
if(p==null)p=$.jG=A.lR(o)
q=r[p]}if(q!=null)return q
q=A.uD(a)
if(q!=null)return q
if(typeof a=="function")return B.kj
t=Object.getPrototypeOf(a)
if(t==null)return B.cM
if(t===Object.prototype)return B.cM
if(typeof r=="function"){p=$.jG
if(p==null)p=$.jG=A.lR(o)
Object.defineProperty(r,p,{value:B.aV,enumerable:false,writable:true,configurable:true})
return B.aV}return B.aV},
nu(a,b){if(a<0||a>4294967295)throw A.b(A.ab(a,0,4294967295,"length",null))
return J.qi(new Array(a),b)},
nv(a,b){if(a<0)throw A.b(A.au("Length must be a non-negative integer: "+a,null))
return A.h(new Array(a),b.k("n<0>"))},
nt(a,b){if(a<0)throw A.b(A.au("Length must be a non-negative integer: "+a,null))
return A.h(new Array(a),b.k("n<0>"))},
qi(a,b){var t=A.h(a,b.k("n<0>"))
t.$flags=1
return t},
qj(a,b){var t=u.W
return J.ma(t.a(a),t.a(b))},
nw(a){if(a<256)switch(a){case 9:case 10:case 11:case 12:case 13:case 32:case 133:case 160:return!0
default:return!1}switch(a){case 5760:case 8192:case 8193:case 8194:case 8195:case 8196:case 8197:case 8198:case 8199:case 8200:case 8201:case 8202:case 8232:case 8233:case 8239:case 8287:case 12288:case 65279:return!0
default:return!1}},
nx(a,b){var t,s
for(t=a.length;b<t;){s=a.charCodeAt(b)
if(s!==32&&s!==13&&!J.nw(s))break;++b}return b},
ny(a,b){var t,s,r
for(t=a.length;b>0;b=s){s=b-1
if(!(s<t))return A.a(a,s)
r=a.charCodeAt(s)
if(r!==32&&r!==13&&!J.nw(r))break}return b},
de(a){if(typeof a=="number"){if(Math.floor(a)==a)return J.e8.prototype
return J.fp.prototype}if(typeof a=="string")return J.c1.prototype
if(a==null)return J.e9.prototype
if(typeof a=="boolean")return J.e7.prototype
if(Array.isArray(a))return J.n.prototype
if(typeof a!="object"){if(typeof a=="function")return J.bD.prototype
if(typeof a=="symbol")return J.ds.prototype
if(typeof a=="bigint")return J.dr.prototype
return a}if(a instanceof A.G)return a
return J.lS(a)},
am(a){if(typeof a=="string")return J.c1.prototype
if(a==null)return a
if(Array.isArray(a))return J.n.prototype
if(typeof a!="object"){if(typeof a=="function")return J.bD.prototype
if(typeof a=="symbol")return J.ds.prototype
if(typeof a=="bigint")return J.dr.prototype
return a}if(a instanceof A.G)return a
return J.lS(a)},
bf(a){if(a==null)return a
if(Array.isArray(a))return J.n.prototype
if(typeof a!="object"){if(typeof a=="function")return J.bD.prototype
if(typeof a=="symbol")return J.ds.prototype
if(typeof a=="bigint")return J.dr.prototype
return a}if(a instanceof A.G)return a
return J.lS(a)},
us(a){if(typeof a=="number")return J.dq.prototype
if(typeof a=="string")return J.c1.prototype
if(a==null)return a
if(!(a instanceof A.G))return J.cT.prototype
return a},
ut(a){if(typeof a=="string")return J.c1.prototype
if(a==null)return a
if(!(a instanceof A.G))return J.cT.prototype
return a},
hu(a){if(a==null)return a
if(typeof a!="object"){if(typeof a=="function")return J.bD.prototype
if(typeof a=="symbol")return J.ds.prototype
if(typeof a=="bigint")return J.dr.prototype
return a}if(a instanceof A.G)return a
return J.lS(a)},
k(a,b){if(a==null)return b==null
if(typeof a!="object")return b!=null&&a===b
return J.de(a).ag(a,b)},
di(a,b){if(typeof b==="number")if(Array.isArray(a)||typeof a=="string"||A.uA(a,a[v.dispatchPropertyName]))if(b>>>0===b&&b<a.length)return a[b]
return J.am(a).h(a,b)},
dj(a,b,c){return J.bf(a).j(a,b,c)},
aW(a,b){return J.bf(a).i(a,b)},
bg(a,b){return J.bf(a).C(a,b)},
pF(a,b){return J.ut(a).e2(a,b)},
pG(a,b){return J.bf(a).J(a,b)},
pH(a){return J.hu(a).e3(a)},
n6(a,b,c){return J.hu(a).bL(a,b,c)},
pI(a,b,c){return J.hu(a).e4(a,b,c)},
m9(a){return J.hu(a).e5(a)},
dY(a,b,c){return J.hu(a).bM(a,b,c)},
pJ(a){return J.bf(a).W(a)},
ma(a,b){return J.us(a).U(a,b)},
n7(a,b){return J.bf(a).a1(a,b)},
n8(a){return J.bf(a).gY(a)},
i(a){return J.de(a).gX(a)},
at(a){return J.bf(a).gE(a)},
an(a){return J.am(a).gl(a)},
pK(a){return J.de(a).gar(a)},
pL(a,b){return J.bf(a).bY(a,b)},
pM(a,b){return J.bf(a).eh(a,b)},
cp(a){return J.de(a).u(a)},
fn:function fn(){},
e7:function e7(){},
e9:function e9(){},
eb:function eb(){},
c2:function c2(){},
fL:function fL(){},
cT:function cT(){},
bD:function bD(){},
dr:function dr(){},
ds:function ds(){},
n:function n(a){this.$ti=a},
fo:function fo(){},
i2:function i2(a){this.$ti=a},
cr:function cr(a,b,c){var _=this
_.a=a
_.b=b
_.c=0
_.d=null
_.$ti=c},
dq:function dq(){},
e8:function e8(){},
fp:function fp(){},
c1:function c1(){}},A={mf:function mf(){},
nB(a){return new A.dt("Field '"+a+"' has been assigned during initialization.")},
i6(a){return new A.dt("Field '"+a+"' has not been initialized.")},
qk(a){return new A.dt("Field '"+a+"' has already been initialized.")},
j(a,b){a=a+b&536870911
a=a+((a&524287)<<10)&536870911
return a^a>>>6},
ax(a){a=a+((a&67108863)<<3)&536870911
a^=a>>>11
return a+((a&16383)<<15)&536870911},
lP(a,b,c){return a},
mU(a){var t,s
for(t=$.aV.length,s=0;s<t;++s)if(a===$.aV[s])return!0
return!1},
bw(a,b,c,d){A.bN(b,"start")
if(c!=null){A.bN(c,"end")
if(b>c)A.d(A.ab(b,0,c,"start",null))}return new A.cS(a,b,c,d.k("cS<0>"))},
nH(a,b,c,d){if(u.bB.b(a))return new A.e2(a,b,c.k("@<0>").ad(d).k("e2<1,2>"))
return new A.bK(a,b,c.k("@<0>").ad(d).k("bK<1,2>"))},
qe(a,b,c){return new A.e1(a,b,c.k("e1<0>"))},
bj(){return new A.cR("No element")},
qg(){return new A.cR("Too many elements")},
nr(){return new A.cR("Too few elements")},
fQ(a,b,c,d,e){if(c-b<=32)A.qG(a,b,c,d,e)
else A.qF(a,b,c,d,e)},
qG(a,b,c,d,e){var t,s,r,q,p,o
for(t=b+1,s=J.am(a);t<=c;++t){r=s.h(a,t)
q=t
for(;;){if(q>b){p=d.$2(s.h(a,q-1),r)
if(typeof p!=="number")return p.M()
p=p>0}else p=!1
if(!p)break
o=q-1
s.j(a,q,s.h(a,o))
q=o}s.j(a,q,r)}},
qF(a2,a3,a4,a5,a6){var t,s,r,q,p,o,n,m,l,k=B.c.D(a4-a3+1,6),j=a3+k,i=a4-k,h=B.c.D(a3+a4,2),g=h-k,f=h+k,e=J.am(a2),d=e.h(a2,j),c=e.h(a2,g),b=e.h(a2,h),a=e.h(a2,f),a0=e.h(a2,i),a1=a5.$2(d,c)
if(typeof a1!=="number")return a1.M()
if(a1>0){t=c
c=d
d=t}a1=a5.$2(a,a0)
if(typeof a1!=="number")return a1.M()
if(a1>0){t=a0
a0=a
a=t}a1=a5.$2(d,b)
if(typeof a1!=="number")return a1.M()
if(a1>0){t=b
b=d
d=t}a1=a5.$2(c,b)
if(typeof a1!=="number")return a1.M()
if(a1>0){t=b
b=c
c=t}a1=a5.$2(d,a)
if(typeof a1!=="number")return a1.M()
if(a1>0){t=a
a=d
d=t}a1=a5.$2(b,a)
if(typeof a1!=="number")return a1.M()
if(a1>0){t=a
a=b
b=t}a1=a5.$2(c,a0)
if(typeof a1!=="number")return a1.M()
if(a1>0){t=a0
a0=c
c=t}a1=a5.$2(c,b)
if(typeof a1!=="number")return a1.M()
if(a1>0){t=b
b=c
c=t}a1=a5.$2(a,a0)
if(typeof a1!=="number")return a1.M()
if(a1>0){t=a0
a0=a
a=t}e.j(a2,j,d)
e.j(a2,h,b)
e.j(a2,i,a0)
e.j(a2,g,e.h(a2,a3))
e.j(a2,f,e.h(a2,a4))
s=a3+1
r=a4-1
q=J.k(a5.$2(c,a),0)
if(q)for(p=s;p<=r;++p){o=e.h(a2,p)
n=a5.$2(o,c)
if(n===0)continue
if(n<0){if(p!==s){e.j(a2,p,e.h(a2,s))
e.j(a2,s,o)}++s}else for(;;){n=a5.$2(e.h(a2,r),c)
if(n>0){--r
continue}else{m=r-1
if(n<0){e.j(a2,p,e.h(a2,s))
l=s+1
e.j(a2,s,e.h(a2,r))
e.j(a2,r,o)
r=m
s=l
break}else{e.j(a2,p,e.h(a2,r))
e.j(a2,r,o)
r=m
break}}}}else for(p=s;p<=r;++p){o=e.h(a2,p)
if(a5.$2(o,c)<0){if(p!==s){e.j(a2,p,e.h(a2,s))
e.j(a2,s,o)}++s}else if(a5.$2(o,a)>0)for(;;)if(a5.$2(e.h(a2,r),a)>0){--r
if(r<p)break
continue}else{m=r-1
if(a5.$2(e.h(a2,r),c)<0){e.j(a2,p,e.h(a2,s))
l=s+1
e.j(a2,s,e.h(a2,r))
e.j(a2,r,o)
s=l}else{e.j(a2,p,e.h(a2,r))
e.j(a2,r,o)}r=m
break}}a1=s-1
e.j(a2,a3,e.h(a2,a1))
e.j(a2,a1,c)
a1=r+1
e.j(a2,a4,e.h(a2,a1))
e.j(a2,a1,a)
A.fQ(a2,a3,s-2,a5,a6)
A.fQ(a2,r+2,a4,a5,a6)
if(q)return
if(s<j&&r>i){while(J.k(a5.$2(e.h(a2,s),c),0))++s
while(J.k(a5.$2(e.h(a2,r),a),0))--r
for(p=s;p<=r;++p){o=e.h(a2,p)
if(a5.$2(o,c)===0){if(p!==s){e.j(a2,p,e.h(a2,s))
e.j(a2,s,o)}++s}else if(a5.$2(o,a)===0)for(;;)if(a5.$2(e.h(a2,r),a)===0){--r
if(r<p)break
continue}else{m=r-1
if(a5.$2(e.h(a2,r),c)<0){e.j(a2,p,e.h(a2,s))
l=s+1
e.j(a2,s,e.h(a2,r))
e.j(a2,r,o)
s=l}else{e.j(a2,p,e.h(a2,r))
e.j(a2,r,o)}r=m
break}}A.fQ(a2,s,r,a5,a6)}else A.fQ(a2,s,r,a5,a6)},
b1:function b1(a){this.a=0
this.b=a},
dt:function dt(a){this.a=a},
c_:function c_(a){this.a=a},
iV:function iV(){},
C:function C(){},
W:function W(){},
cS:function cS(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.$ti=d},
aH:function aH(a,b,c){var _=this
_.a=a
_.b=b
_.c=0
_.d=null
_.$ti=c},
bK:function bK(a,b,c){this.a=a
this.b=b
this.$ti=c},
e2:function e2(a,b,c){this.a=a
this.b=b
this.$ti=c},
en:function en(a,b,c){var _=this
_.a=null
_.b=a
_.c=b
_.$ti=c},
X:function X(a,b,c){this.a=a
this.b=b
this.$ti=c},
a3:function a3(a,b,c){this.a=a
this.b=b
this.$ti=c},
cU:function cU(a,b,c){this.a=a
this.b=b
this.$ti=c},
cu:function cu(a){this.$ti=a},
e3:function e3(a){this.$ti=a},
eE:function eE(a,b){this.a=a
this.$ti=b},
bQ:function bQ(a,b){this.a=a
this.$ti=b},
e5:function e5(a,b,c){this.a=a
this.b=b
this.$ti=c},
e1:function e1(a,b,c){this.a=a
this.b=b
this.$ti=c},
e6:function e6(a,b,c){var _=this
_.a=a
_.b=b
_.c=-1
_.$ti=c},
aS:function aS(){},
bx:function bx(){},
dH:function dH(){},
cQ:function cQ(a,b){this.a=a
this.$ti=b},
V(a,b,c){var t,s,r,q,p,o,n,m=A.u(a),l=A.ae(new A.I(a,m.k("I<1>")),!0,b),k=l.length,j=0
for(;;){if(!(j<k)){t=!0
break}s=l[j]
if(typeof s!="string"||"__proto__"===s){t=!1
break}++j}if(t){r={}
for(q=0,j=0;j<l.length;l.length===k||(0,A.w)(l),++j,q=p){s=l[j]
c.a(a.h(0,s))
p=q+1
r[s]=q}o=A.ae(new A.ba(a,m.k("ba<2>")),!0,c)
n=new A.ac(r,o,b.k("@<0>").ad(c).k("ac<1,2>"))
n.$keys=l
return n}return new A.e0(A.qn(a,b,c),b.k("@<0>").ad(c).k("e0<1,2>"))},
q9(){throw A.b(A.aO("Cannot modify unmodifiable Map"))},
md(){throw A.b(A.aO("Cannot modify constant Set"))},
pg(a){var t=A.pf(a)
if(t!=null)return t
return"minified:"+a},
uA(a,b){var t
if(b!=null){t=b.x
if(t!=null)return t}return u.dX.b(a)},
E(a){var t
if(typeof a=="string")return a
if(typeof a=="number"){if(a!==0)return""+a}else if(!0===a)return"true"
else if(!1===a)return"false"
else if(a==null)return"null"
t=J.cp(a)
return t},
cg(a){var t,s=$.nK
if(s==null)s=$.nK=Symbol("identityHashCode")
t=a[s]
if(t==null){t=Math.random()*0x3fffffff|0
a[s]=t}return t},
qz(a,b){var t,s,r,q,p,o=null,n=/^\s*[+-]?((0x[a-f0-9]+)|(\d+)|([a-z0-9]+))\s*$/i.exec(a)
if(n==null)return o
if(3>=n.length)return A.a(n,3)
t=n[3]
if(b==null){if(t!=null)return parseInt(a,10)
if(n[2]!=null)return parseInt(a,16)
return o}if(b<2||b>36)throw A.b(A.ab(b,2,36,"radix",o))
if(b===10&&t!=null)return parseInt(a,10)
if(b<10||t==null){s=b<=10?47+b:86+b
r=n[1]
for(q=r.length,p=0;p<q;++p)if((r.charCodeAt(p)|32)>s)return o}return parseInt(a,b)},
fM(a){var t,s,r,q
if(a instanceof A.G)return A.aJ(A.ak(a),null)
t=J.de(a)
if(t===B.ki||t===B.kk||u.cx.b(a)){s=B.aY(a)
if(s!=="Object"&&s!=="")return s
r=a.constructor
if(typeof r=="function"){q=r.name
if(typeof q=="string"&&q!=="Object"&&q!=="")return q}}return A.aJ(A.ak(a),null)},
nN(a){var t,s,r
if(a==null||typeof a=="number"||A.lA(a))return J.cp(a)
if(typeof a=="string")return JSON.stringify(a)
if(a instanceof A.bZ)return a.u(0)
if(a instanceof A.aI)return a.dZ(!0)
t=$.pE()
for(s=0;s<1;++s){r=t[s].hO(a)
if(r!=null)return r}return"Instance of '"+A.fM(a)+"'"},
nJ(a){var t,s,r,q,p=a.length
if(p<=500)return String.fromCharCode.apply(null,a)
for(t="",s=0;s<p;s=r){r=s+500
q=r<p?r:p
t+=String.fromCharCode.apply(null,a.slice(s,q))}return t},
qA(a){var t,s,r,q=A.h([],u.t)
for(t=a.length,s=0;s<a.length;a.length===t||(0,A.w)(a),++s){r=a[s]
if(!A.hr(r))throw A.b(A.cn(r))
if(r<=65535)B.a.i(q,r)
else if(r<=1114111){B.a.i(q,55296+(B.c.T(r-65536,10)&1023))
B.a.i(q,56320+(r&1023))}else throw A.b(A.cn(r))}return A.nJ(q)},
nO(a){var t,s,r
for(t=a.length,s=0;s<t;++s){r=a[s]
if(!A.hr(r))throw A.b(A.cn(r))
if(r<0)throw A.b(A.cn(r))
if(r>65535)return A.qA(a)}return A.nJ(a)},
qB(a,b,c){var t,s,r,q
if(c<=500&&b===0&&c===a.length)return String.fromCharCode.apply(null,a)
for(t=b,s="";t<c;t=r){r=t+500
q=r<c?r:c
s+=String.fromCharCode.apply(null,a.subarray(t,q))}return s},
L(a){var t
if(0<=a){if(a<=65535)return String.fromCharCode(a)
if(a<=1114111){t=a-65536
return String.fromCharCode((B.c.T(t,10)|55296)>>>0,t&1023|56320)}}throw A.b(A.ab(a,0,1114111,null,null))},
qC(a,b,c,d,e,f,g,h,i){var t,s,r,q=b-1
if(a<100){a+=400
q-=4800}t=B.c.L(h,1000)
s=Date.UTC(a,q,c,d,e,f,g+B.c.D(h-t,1000))
r=!0
if(!isNaN(s))if(!(s<-864e13))if(!(s>864e13))r=s===864e13&&t!==0
if(r)return null
return s},
dF(a){if(a.date===void 0)a.date=new Date(a.a)
return a.date},
qy(a){var t=A.dF(a).getUTCFullYear()+0
return t},
nM(a){var t=A.dF(a).getUTCMonth()+1
return t},
nL(a){var t=A.dF(a).getUTCDate()+0
return t},
qu(a){var t=A.dF(a).getUTCHours()+0
return t},
qw(a){var t=A.dF(a).getUTCMinutes()+0
return t},
qx(a){var t=A.dF(a).getUTCSeconds()+0
return t},
qv(a){var t=A.dF(a).getUTCMilliseconds()+0
return t},
a1(a){throw A.b(A.cn(a))},
a(a,b){if(a==null)J.an(a)
throw A.b(A.ht(a,b))},
ht(a,b){var t,s="index",r=null
if(!A.hr(b))return new A.bh(!0,b,s,r)
t=J.an(a)
if(b<0||b>=t)return A.hZ(b,t,a,r,s)
return new A.bM(r,r,!0,b,s,"Value not in range")},
un(a,b,c){if(a>c)return A.ab(a,0,c,"start",null)
if(b!=null)if(b<a||b>c)return A.ab(b,a,c,"end",null)
return new A.bh(!0,b,"end",null)},
cn(a){return new A.bh(!0,a,null,null)},
b(a){return A.ah(a,new Error())},
ah(a,b){var t
if(a==null)a=new A.eA()
b.dartException=a
t=A.uO
if("defineProperty" in Object){Object.defineProperty(b,"message",{get:t})
b.name=""}else b.toString=t
return b},
uO(){return J.cp(this.dartException)},
d(a,b){throw A.ah(a,b==null?new Error():b)},
q(a,b,c){var t
if(b==null)b=0
if(c==null)c=0
t=Error()
A.d(A.ti(a,b,c),t)},
ti(a,b,c){var t,s,r,q,p,o,n,m,l
if(typeof b=="string")t=b
else{s="[]=;add;removeWhere;retainWhere;removeRange;setRange;setInt8;setInt16;setInt32;setUint8;setUint16;setUint32;setFloat32;setFloat64".split(";")
r=s.length
q=b
if(q>r){c=q/r|0
q%=r}t=s[q]}p=typeof c=="string"?c:"modify;remove from;add to".split(";")[c]
o=u.gs.b(a)?"list":"ByteData"
n=a.$flags|0
m="a "
if((n&4)!==0)l="constant "
else if((n&2)!==0){l="unmodifiable "
m="an "}else l=(n&1)!==0?"fixed-length ":""
return new A.eD("'"+t+"': Cannot "+p+" "+m+l+o)},
w(a){throw A.b(A.a5(a))},
bP(a){var t,s,r,q,p,o
a=A.pd(a.replace(String({}),"$receiver$"))
t=a.match(/\\\$[a-zA-Z]+\\\$/g)
if(t==null)t=A.h([],u.s)
s=t.indexOf("\\$arguments\\$")
r=t.indexOf("\\$argumentsExpr\\$")
q=t.indexOf("\\$expr\\$")
p=t.indexOf("\\$method\\$")
o=t.indexOf("\\$receiver\\$")
return new A.iW(a.replace(new RegExp("\\\\\\$arguments\\\\\\$","g"),"((?:x|[^x])*)").replace(new RegExp("\\\\\\$argumentsExpr\\\\\\$","g"),"((?:x|[^x])*)").replace(new RegExp("\\\\\\$expr\\\\\\$","g"),"((?:x|[^x])*)").replace(new RegExp("\\\\\\$method\\\\\\$","g"),"((?:x|[^x])*)").replace(new RegExp("\\\\\\$receiver\\\\\\$","g"),"((?:x|[^x])*)"),s,r,q,p,o)},
iX(a){return function($expr$){var $argumentsExpr$="$arguments$"
try{$expr$.$method$($argumentsExpr$)}catch(t){return t.message}}(a)},
nT(a){return function($expr$){try{$expr$.$method$}catch(t){return t.message}}(a)},
mg(a,b){var t=b==null,s=t?null:b.method
return new A.fq(a,s,t?null:b.receiver)},
a4(a){if(a==null)return new A.iS(a)
if(typeof a!=="object")return a
if("dartException" in a)return A.dg(a,a.dartException)
return A.u9(a)},
dg(a,b){if(u.fz.b(b))if(b.$thrownJsError==null)b.$thrownJsError=a
return b},
u9(a){var t,s,r,q,p,o,n,m,l,k,j,i,h
if(!("message" in a))return a
t=a.message
if("number" in a&&typeof a.number=="number"){s=a.number
r=s&65535
if((B.c.T(s,16)&8191)===10)switch(r){case 438:return A.dg(a,A.mg(A.E(t)+" (Error "+r+")",null))
case 445:case 5007:A.E(t)
return A.dg(a,new A.et())}}if(a instanceof TypeError){q=$.pk()
p=$.pl()
o=$.pm()
n=$.pn()
m=$.pq()
l=$.pr()
k=$.pp()
$.po()
j=$.pt()
i=$.ps()
h=q.aK(t)
if(h!=null)return A.dg(a,A.mg(A.aC(t),h))
else{h=p.aK(t)
if(h!=null){h.method="call"
return A.dg(a,A.mg(A.aC(t),h))}else if(o.aK(t)!=null||n.aK(t)!=null||m.aK(t)!=null||l.aK(t)!=null||k.aK(t)!=null||n.aK(t)!=null||j.aK(t)!=null||i.aK(t)!=null){A.aC(t)
return A.dg(a,new A.et())}}return A.dg(a,new A.fV(typeof t=="string"?t:""))}if(a instanceof RangeError){if(typeof t=="string"&&t.indexOf("call stack")!==-1)return new A.ez()
t=function(b){try{return String(b)}catch(g){}return null}(a)
return A.dg(a,new A.bh(!1,null,null,typeof t=="string"?t.replace(/^RangeError:\s*/,""):t))}if(typeof InternalError=="function"&&a instanceof InternalError)if(typeof t=="string"&&t==="too much recursion")return new A.ez()
return a},
lZ(a){if(a==null)return J.i(a)
if(typeof a=="object")return A.cg(a)
return J.i(a)},
ui(a){if(typeof a=="number")return B.j.gX(a)
if(a instanceof A.hk)return A.cg(a)
if(a instanceof A.aI)return a.gX(a)
return A.lZ(a)},
p7(a,b){var t,s,r,q=a.length
for(t=0;t<q;t=r){s=t+1
r=s+1
b.j(0,a[t],a[s])}return b},
uq(a,b){var t,s=a.length
for(t=0;t<s;++t)b.i(0,a[t])
return b},
tx(a,b,c,d,e,f){u.Z.a(a)
switch(A.A(b)){case 0:return a.$0()
case 1:return a.$1(c)
case 2:return a.$2(c,d)
case 3:return a.$3(c,d,e)
case 4:return a.$4(c,d,e,f)}throw A.b(new A.jm("Unsupported number of arguments for wrapped closure"))},
uj(a,b){var t=a.$identity
if(!!t)return t
t=A.uk(a,b)
a.$identity=t
return t},
uk(a,b){var t
switch(b){case 0:t=a.$0
break
case 1:t=a.$1
break
case 2:t=a.$2
break
case 3:t=a.$3
break
case 4:t=a.$4
break
default:t=null}if(t!=null)return t.bind(a)
return function(c,d,e){return function(f,g,h,i){return e(c,d,f,g,h,i)}}(a,b,A.tx)},
q7(a1){var t,s,r,q,p,o,n,m,l,k,j=a1.co,i=a1.iS,h=a1.iI,g=a1.nDA,f=a1.aI,e=a1.fs,d=a1.cs,c=e[0],b=d[0],a=j[c],a0=a1.fT
a0.toString
t=i?Object.create(new A.fR().constructor.prototype):Object.create(new A.dk(null,null).constructor.prototype)
t.$initialize=t.constructor
s=i?function static_tear_off(){this.$initialize()}:function tear_off(a2,a3){this.$initialize(a2,a3)}
t.constructor=s
s.prototype=t
t.$_name=c
t.$_target=a
r=!i
if(r)q=A.nn(c,a,h,g)
else{t.$static_name=c
q=a}t.$S=A.q3(a0,i,h)
t[b]=q
for(p=q,o=1;o<e.length;++o){n=e[o]
if(typeof n=="string"){m=j[n]
l=n
n=m}else l=""
k=d[o]
if(k!=null){if(r)n=A.nn(l,n,h,g)
t[k]=n}if(o===f)p=n}t.$C=p
t.$R=a1.rC
t.$D=a1.dV
return s},
q3(a,b,c){if(typeof a=="number")return a
if(typeof a=="string"){if(b)throw A.b("Cannot compute signature for static tearoff.")
return function(d,e){return function(){return e(this,d)}}(a,A.pN)}throw A.b("Error in functionType of tearoff")},
q4(a,b,c,d){var t=A.nd
switch(b?-1:a){case 0:return function(e,f){return function(){return f(this)[e]()}}(c,t)
case 1:return function(e,f){return function(g){return f(this)[e](g)}}(c,t)
case 2:return function(e,f){return function(g,h){return f(this)[e](g,h)}}(c,t)
case 3:return function(e,f){return function(g,h,i){return f(this)[e](g,h,i)}}(c,t)
case 4:return function(e,f){return function(g,h,i,j){return f(this)[e](g,h,i,j)}}(c,t)
case 5:return function(e,f){return function(g,h,i,j,k){return f(this)[e](g,h,i,j,k)}}(c,t)
default:return function(e,f){return function(){return e.apply(f(this),arguments)}}(d,t)}},
nn(a,b,c,d){if(c)return A.q6(a,b,d)
return A.q4(b.length,d,a,b)},
q5(a,b,c,d){var t=A.nd,s=A.pO
switch(b?-1:a){case 0:throw A.b(new A.fP("Intercepted function with no arguments."))
case 1:return function(e,f,g){return function(){return f(this)[e](g(this))}}(c,s,t)
case 2:return function(e,f,g){return function(h){return f(this)[e](g(this),h)}}(c,s,t)
case 3:return function(e,f,g){return function(h,i){return f(this)[e](g(this),h,i)}}(c,s,t)
case 4:return function(e,f,g){return function(h,i,j){return f(this)[e](g(this),h,i,j)}}(c,s,t)
case 5:return function(e,f,g){return function(h,i,j,k){return f(this)[e](g(this),h,i,j,k)}}(c,s,t)
case 6:return function(e,f,g){return function(h,i,j,k,l){return f(this)[e](g(this),h,i,j,k,l)}}(c,s,t)
default:return function(e,f,g){return function(){var r=[g(this)]
Array.prototype.push.apply(r,arguments)
return e.apply(f(this),r)}}(d,s,t)}},
q6(a,b,c){var t,s
if($.nb==null)$.nb=A.na("interceptor")
if($.nc==null)$.nc=A.na("receiver")
t=b.length
s=A.q5(t,c,a,b)
return s},
mQ(a){return A.q7(a)},
pN(a,b){return A.f0(v.typeUniverse,A.ak(a.a),b)},
nd(a){return a.a},
pO(a){return a.b},
na(a){var t,s,r,q=new A.dk("receiver","interceptor"),p=Object.getOwnPropertyNames(q)
p.$flags=1
t=p
for(p=t.length,s=0;s<p;++s){r=t[s]
if(q[r]===a)return r}throw A.b(A.au("Field name "+a+" not found.",null))},
lR(a){return v.getIsolateTag(a)},
vv(a,b,c){Object.defineProperty(a,b,{value:c,enumerable:false,writable:true,configurable:true})},
uD(a){var t,s,r,q,p,o=A.aC($.p9.$1(a)),n=$.lQ[o]
if(n!=null){Object.defineProperty(a,v.dispatchPropertyName,{value:n,enumerable:false,writable:true,configurable:true})
return n.i}t=$.lW[o]
if(t!=null)return t
s=v.interceptorsByTag[o]
if(s==null){r=A.da($.p2.$2(a,o))
if(r!=null){n=$.lQ[r]
if(n!=null){Object.defineProperty(a,v.dispatchPropertyName,{value:n,enumerable:false,writable:true,configurable:true})
return n.i}t=$.lW[r]
if(t!=null)return t
s=v.interceptorsByTag[r]
o=r}}if(s==null)return null
t=s.prototype
q=o[0]
if(q==="!"){n=A.lY(t)
$.lQ[o]=n
Object.defineProperty(a,v.dispatchPropertyName,{value:n,enumerable:false,writable:true,configurable:true})
return n.i}if(q==="~"){$.lW[o]=t
return t}if(q==="-"){p=A.lY(t)
Object.defineProperty(Object.getPrototypeOf(a),v.dispatchPropertyName,{value:p,enumerable:false,writable:true,configurable:true})
return p.i}if(q==="+")return A.pb(a,t)
if(q==="*")throw A.b(A.nU(o))
if(v.leafTags[o]===true){p=A.lY(t)
Object.defineProperty(Object.getPrototypeOf(a),v.dispatchPropertyName,{value:p,enumerable:false,writable:true,configurable:true})
return p.i}else return A.pb(a,t)},
pb(a,b){var t=Object.getPrototypeOf(a)
Object.defineProperty(t,v.dispatchPropertyName,{value:J.mW(b,t,null,null),enumerable:false,writable:true,configurable:true})
return b},
lY(a){return J.mW(a,!1,null,!!a.$icw)},
uF(a,b,c){var t=b.prototype
if(v.leafTags[a]===true)return A.lY(t)
else return J.mW(t,c,null,null)},
ux(){if(!0===$.mS)return
$.mS=!0
A.uy()},
uy(){var t,s,r,q,p,o,n,m
$.lQ=Object.create(null)
$.lW=Object.create(null)
A.uw()
t=v.interceptorsByTag
s=Object.getOwnPropertyNames(t)
if(typeof window!="undefined"){window
r=function(){}
for(q=0;q<s.length;++q){p=s[q]
o=$.pc.$1(p)
if(o!=null){n=A.uF(p,t[p],o)
if(n!=null){Object.defineProperty(o,v.dispatchPropertyName,{value:n,enumerable:false,writable:true,configurable:true})
r.prototype=o}}}}for(q=0;q<s.length;++q){p=s[q]
if(/^[A-Za-z_]/.test(p)){m=t[p]
t["!"+p]=m
t["~"+p]=m
t["-"+p]=m
t["+"+p]=m
t["*"+p]=m}}},
uw(){var t,s,r,q,p,o,n=B.cU()
n=A.dT(B.cV,A.dT(B.cW,A.dT(B.aZ,A.dT(B.aZ,A.dT(B.cX,A.dT(B.cY,A.dT(B.cZ(B.aY),n)))))))
if(typeof dartNativeDispatchHooksTransformer!="undefined"){t=dartNativeDispatchHooksTransformer
if(typeof t=="function")t=[t]
if(Array.isArray(t))for(s=0;s<t.length;++s){r=t[s]
if(typeof r=="function")n=r(n)||n}}q=n.getTag
p=n.getUnknownTag
o=n.prototypeForTag
$.p9=new A.lT(q)
$.p2=new A.lU(p)
$.pc=new A.lV(o)},
dT(a,b){return a(b)||b},
rc(a,b){var t,s
for(t=0;t<a.length;++t){s=a[t]
if(!(t<b.length))return A.a(b,t)
if(!J.k(s,b[t]))return!1}return!0},
um(a,b){var t=b.length,s=v.rttc[""+t+";"+a]
if(s==null)return null
if(t===0)return s
if(t===s.length)return s.apply(null,b)
return s(b)},
nz(a,b,c,d,e,f){var t=b?"m":"",s=c?"":"i",r=d?"u":"",q=e?"s":"",p=function(g,h){try{return new RegExp(g,h)}catch(o){return o}}(a,t+s+r+q+f)
if(p instanceof RegExp)return p
throw A.b(A.e4("Illegal RegExp pattern ("+String(p)+")",a,null))},
uI(a,b,c){var t
if(typeof b=="string")return a.indexOf(b,c)>=0
else if(b instanceof A.ea){t=B.e.bA(a,c)
return b.b.test(t)}else return!J.pF(b,B.e.bA(a,c)).gaq(0)},
p6(a){if(a.indexOf("$",0)>=0)return a.replace(/\$/g,"$$$$")
return a},
uK(a,b,c,d){var t=b.dh(a,d)
if(t==null)return a
return A.uM(a,t.b.index,t.ge9(),c)},
pd(a){if(/[[\]{}()*+?.\\^$|]/.test(a))return a.replace(/[[\]{}()*+?.\\^$|]/g,"\\$&")
return a},
co(a,b,c){var t=A.uJ(a,b,c)
return t},
uJ(a,b,c){var t,s,r
if(b===""){if(a==="")return c
t=a.length
for(s=c,r=0;r<t;++r)s=s+a[r]+c
return s.charCodeAt(0)==0?s:s}if(a.indexOf(b,0)<0)return a
if(a.length<500||c.indexOf("$",0)>=0)return a.split(b).join(c)
return a.replace(new RegExp(A.pd(b),"g"),A.p6(c))},
uL(a,b,c,d){return d===0?a.replace(b.b,A.p6(c)):A.uK(a,b,c,d)},
uM(a,b,c,d){return a.substring(0,b)+d+a.substring(c)},
v:function v(a,b){this.a=a
this.b=b},
eS:function eS(a,b){this.a=a
this.b=b},
az:function az(a,b,c){this.a=a
this.b=b
this.c=c},
by:function by(a){this.a=a},
dM:function dM(a){this.a=a},
eT:function eT(a){this.a=a},
e0:function e0(a,b){this.a=a
this.$ti=b},
dn:function dn(){},
ac:function ac(a,b,c){this.a=a
this.b=b
this.$ti=c},
eL:function eL(a,b){this.a=a
this.$ti=b},
bS:function bS(a,b,c){var _=this
_.a=a
_.b=b
_.c=0
_.d=null
_.$ti=c},
aB:function aB(a,b){this.a=a
this.$ti=b},
dp:function dp(){},
aL:function aL(a,b,c){this.a=a
this.b=b
this.$ti=c},
F:function F(a,b){this.a=a
this.$ti=b},
ew:function ew(){},
iW:function iW(a,b,c,d,e,f){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f},
et:function et(){},
fq:function fq(a,b,c){this.a=a
this.b=b
this.c=c},
fV:function fV(a){this.a=a},
iS:function iS(a){this.a=a},
bZ:function bZ(){},
fa:function fa(){},
fb:function fb(){},
fT:function fT(){},
fR:function fR(){},
dk:function dk(a,b){this.a=a
this.b=b},
fP:function fP(a){this.a=a},
aT:function aT(a){var _=this
_.a=0
_.f=_.e=_.d=_.c=_.b=null
_.r=0
_.$ti=a},
i3:function i3(a){this.a=a},
iL:function iL(a,b){var _=this
_.a=a
_.b=b
_.d=_.c=null},
I:function I(a,b){this.a=a
this.$ti=b},
cM:function cM(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=null
_.$ti=d},
ba:function ba(a,b){this.a=a
this.$ti=b},
cN:function cN(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=null
_.$ti=d},
a9:function a9(a,b){this.a=a
this.$ti=b},
cL:function cL(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=null
_.$ti=d},
ec:function ec(a){var _=this
_.a=0
_.f=_.e=_.d=_.c=_.b=null
_.r=0
_.$ti=a},
cx:function cx(a){var _=this
_.a=0
_.f=_.e=_.d=_.c=_.b=null
_.r=0
_.$ti=a},
lT:function lT(a){this.a=a},
lU:function lU(a){this.a=a},
lV:function lV(a){this.a=a},
aI:function aI(){},
d2:function d2(){},
dL:function dL(){},
cj:function cj(){},
ea:function ea(a,b){var _=this
_.a=a
_.b=b
_.e=_.d=_.c=null},
eN:function eN(a){this.b=a},
fW:function fW(a,b,c){this.a=a
this.b=b
this.c=c},
fX:function fX(a,b,c){var _=this
_.a=a
_.b=b
_.c=c
_.d=null},
fS:function fS(a,b){this.a=a
this.c=b},
hh:function hh(a,b,c){this.a=a
this.b=b
this.c=c},
hi:function hi(a,b,c){var _=this
_.a=a
_.b=b
_.c=c
_.d=null},
uN(a){throw A.ah(A.nB(a),new Error())},
f(){throw A.ah(A.i6(""),new Error())},
aK(){throw A.ah(A.qk(""),new Error())},
mY(){throw A.ah(A.nB(""),new Error())},
qU(){var t=new A.fZ("")
return t.b=t},
jl(a){var t=new A.fZ(a)
return t.b=t},
fZ:function fZ(a){this.a=a
this.b=null},
f5(a,b,c){},
a0(a){var t,s,r
if(u.iy.b(a))return a
t=J.am(a)
s=A.bJ(t.gl(a),null,!1,u.z)
for(r=0;r<t.gl(a);++r)B.a.j(s,r,t.h(a,r))
return s},
qq(a,b,c){A.f5(a,b,c)
return c==null?new DataView(a,b):new DataView(a,b,c)},
iR(a){return new Uint16Array(A.a0(a))},
qr(a,b,c){A.f5(a,b,c)
if(c==null)c=B.c.D(a.byteLength-b,2)
return new Uint16Array(a,b,c)},
nI(a){return new Uint8Array(a)},
er(a){return new Uint8Array(A.a0(a))},
qs(a,b,c){A.f5(a,b,c)
return c==null?new Uint8Array(a,b):new Uint8Array(a,b,c)},
hp(a,b,c){if(a>>>0!==a||a>=c)throw A.b(A.ht(b,a))},
tc(a,b,c){var t
if(!(a>>>0!==a))if(b==null)t=a>c
else t=b>>>0!==b||a>b||b>c
else t=!0
if(t)throw A.b(A.un(a,b,c))
if(b==null)return c
return b},
cO:function cO(){},
ep:function ep(){},
kj:function kj(a){this.a=a},
eo:function eo(){},
bb:function bb(){},
bu:function bu(){},
fI:function fI(){},
eq:function eq(){},
fJ:function fJ(){},
bL:function bL(){},
eP:function eP(){},
eQ:function eQ(){},
ml(a,b){var t=b.c
return t==null?b.c=A.eZ(a,"nq",[b.x]):t},
nQ(a){var t=a.w
if(t===6||t===7)return A.nQ(a.x)
return t===11||t===12},
qE(a){return a.as},
mX(a,b){var t,s=b.length
for(t=0;t<s;++t)if(!a[t].b(b[t]))return!1
return!0},
K(a){return A.ki(v.typeUniverse,a,!1)},
db(a0,a1,a2,a3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a=a1.w
switch(a){case 5:case 1:case 2:case 3:case 4:return a1
case 6:t=a1.x
s=A.db(a0,t,a2,a3)
if(s===t)return a1
return A.of(a0,s,!0)
case 7:t=a1.x
s=A.db(a0,t,a2,a3)
if(s===t)return a1
return A.oe(a0,s,!0)
case 8:r=a1.y
q=A.dS(a0,r,a2,a3)
if(q===r)return a1
return A.eZ(a0,a1.x,q)
case 9:p=a1.x
o=A.db(a0,p,a2,a3)
n=a1.y
m=A.dS(a0,n,a2,a3)
if(o===p&&m===n)return a1
return A.my(a0,o,m)
case 10:l=a1.x
k=a1.y
j=A.dS(a0,k,a2,a3)
if(j===k)return a1
return A.og(a0,l,j)
case 11:i=a1.x
h=A.db(a0,i,a2,a3)
g=a1.y
f=A.u2(a0,g,a2,a3)
if(h===i&&f===g)return a1
return A.od(a0,h,f)
case 12:e=a1.y
a3+=e.length
d=A.dS(a0,e,a2,a3)
p=a1.x
o=A.db(a0,p,a2,a3)
if(d===e&&o===p)return a1
return A.mz(a0,o,d,!0)
case 13:c=a1.x
if(c<a3)return a1
b=a2[c-a3]
if(b==null)return a1
return b
default:throw A.b(A.f8("Attempted to substitute unexpected RTI kind "+a))}},
dS(a,b,c,d){var t,s,r,q,p=b.length,o=A.kl(p)
for(t=!1,s=0;s<p;++s){r=b[s]
q=A.db(a,r,c,d)
if(q!==r)t=!0
o[s]=q}return t?o:b},
u3(a,b,c,d){var t,s,r,q,p,o,n=b.length,m=A.kl(n)
for(t=!1,s=0;s<n;s+=3){r=b[s]
q=b[s+1]
p=b[s+2]
o=A.db(a,p,c,d)
if(o!==p)t=!0
m.splice(s,3,r,q,o)}return t?m:b},
u2(a,b,c,d){var t,s=b.a,r=A.dS(a,s,c,d),q=b.b,p=A.dS(a,q,c,d),o=b.c,n=A.u3(a,o,c,d)
if(r===s&&p===q&&n===o)return b
t=new A.h8()
t.a=r
t.b=p
t.c=n
return t},
h(a,b){a[v.arrayRti]=b
return a},
p3(a){var t=a.$S
if(t!=null){if(typeof t=="number")return A.uv(t)
return a.$S()}return null},
uz(a,b){var t
if(A.nQ(b))if(a instanceof A.bZ){t=A.p3(a)
if(t!=null)return t}return A.ak(a)},
ak(a){if(a instanceof A.G)return A.u(a)
if(Array.isArray(a))return A.N(a)
return A.mL(J.de(a))},
N(a){var t=a[v.arrayRti],s=u.dG
if(t==null)return s
if(t.constructor!==s.constructor)return s
return t},
u(a){var t=a.$ti
return t!=null?t:A.mL(a)},
mL(a){var t=a.constructor,s=t.$ccache
if(s!=null)return s
return A.tv(a,t)},
tv(a,b){var t=a instanceof A.bZ?Object.getPrototypeOf(Object.getPrototypeOf(a)).constructor:b,s=A.rl(v.typeUniverse,t.name)
b.$ccache=s
return s},
uv(a){var t,s=v.types,r=s[a]
if(typeof r=="string"){t=A.ki(v.typeUniverse,r,!1)
s[a]=t
return t}return r},
uu(a){return A.dd(A.u(a))},
mO(a){var t
if(a instanceof A.aI)return A.uo(a.$r,a.bE())
t=a instanceof A.bZ?A.p3(a):null
if(t!=null)return t
if(u.aJ.b(a))return J.pK(a).a
if(Array.isArray(a))return A.N(a)
return A.ak(a)},
dd(a){var t=a.r
return t==null?a.r=new A.hk(a):t},
uo(a,b){var t,s,r=b,q=r.length
if(q===0)return u.aK
if(0>=q)return A.a(r,0)
t=A.f0(v.typeUniverse,A.mO(r[0]),"@<0>")
for(s=1;s<q;++s){if(!(s<r.length))return A.a(r,s)
t=A.oi(v.typeUniverse,t,A.mO(r[s]))}return A.f0(v.typeUniverse,t,a)},
dW(a){return A.dd(A.ki(v.typeUniverse,a,!1))},
tu(a){var t=this
t.b=A.u1(t)
return t.b(a)},
u1(a){var t,s,r,q,p
if(a===u.K)return A.tD
if(A.df(a))return A.tH
t=a.w
if(t===6)return A.tq
if(t===1)return A.oO
if(t===7)return A.ty
s=A.u_(a)
if(s!=null)return s
if(t===8){r=a.x
if(a.y.every(A.df)){a.f="$i"+r
if(r==="r")return A.tB
if(a===u.bp)return A.tA
return A.tG}}else if(t===10){q=A.um(a.x,a.y)
p=q==null?A.oO:q
return p==null?A.mI(p):p}return A.to},
u_(a){if(a.w===8){if(a===u.S)return A.hr
if(a===u.i||a===u.cZ)return A.tC
if(a===u.N)return A.tF
if(a===u.y)return A.lA}return null},
tt(a){var t=this,s=A.tn
if(A.df(t))s=A.t6
else if(t===u.K)s=A.mI
else if(A.dV(t)){s=A.tp
if(t===u.I)s=A.t
else if(t===u.jv)s=A.da
else if(t===u.o9)s=A.b5
else if(t===u.jh)s=A.oG
else if(t===u.jX)s=A.t3
else if(t===u.cV)s=A.t5}else if(t===u.S)s=A.A
else if(t===u.N)s=A.aC
else if(t===u.y)s=A.mG
else if(t===u.cZ)s=A.mH
else if(t===u.i)s=A.oF
else if(t===u.bp)s=A.t4
t.a=s
return t.a(a)},
to(a){var t=this
if(a==null)return A.dV(t)
return A.pa(v.typeUniverse,A.uz(a,t),t)},
tq(a){if(a==null)return!0
return this.x.b(a)},
tG(a){var t,s=this
if(a==null)return A.dV(s)
t=s.f
if(a instanceof A.G)return!!a[t]
return!!J.de(a)[t]},
tB(a){var t,s=this
if(a==null)return A.dV(s)
if(typeof a!="object")return!1
if(Array.isArray(a))return!0
t=s.f
if(a instanceof A.G)return!!a[t]
return!!J.de(a)[t]},
tA(a){var t=this
if(a==null)return!1
if(typeof a=="object"){if(a instanceof A.G)return!!a[t.f]
return!0}if(typeof a=="function")return!0
return!1},
oN(a){if(typeof a=="object"){if(a instanceof A.G)return u.bp.b(a)
return!0}if(typeof a=="function")return!0
return!1},
tn(a){var t=this
if(a==null){if(A.dV(t))return a}else if(t.b(a))return a
throw A.ah(A.oI(a,t),new Error())},
tp(a){var t=this
if(a==null||t.b(a))return a
throw A.ah(A.oI(a,t),new Error())},
oI(a,b){return new A.dO("TypeError: "+A.o4(a,A.aJ(b,null)))},
uf(a,b,c,d){if(A.pa(v.typeUniverse,a,b))return a
throw A.ah(A.rd("The type argument '"+A.aJ(a,null)+"' is not a subtype of the type variable bound '"+A.aJ(b,null)+"' of type variable '"+c+"' in '"+d+"'."),new Error())},
o4(a,b){return A.fg(a)+": type '"+A.aJ(A.mO(a),null)+"' is not a subtype of type '"+b+"'"},
rd(a){return new A.dO("TypeError: "+a)},
b4(a,b){return new A.dO("TypeError: "+A.o4(a,b))},
ty(a){var t=this
return t.x.b(a)||A.ml(v.typeUniverse,t).b(a)},
tD(a){return a!=null},
mI(a){if(a!=null)return a
throw A.ah(A.b4(a,"Object"),new Error())},
tH(a){return!0},
t6(a){return a},
oO(a){return!1},
lA(a){return!0===a||!1===a},
mG(a){if(!0===a)return!0
if(!1===a)return!1
throw A.ah(A.b4(a,"bool"),new Error())},
b5(a){if(!0===a)return!0
if(!1===a)return!1
if(a==null)return a
throw A.ah(A.b4(a,"bool?"),new Error())},
oF(a){if(typeof a=="number")return a
throw A.ah(A.b4(a,"double"),new Error())},
t3(a){if(typeof a=="number")return a
if(a==null)return a
throw A.ah(A.b4(a,"double?"),new Error())},
hr(a){return typeof a=="number"&&Math.floor(a)===a},
A(a){if(typeof a=="number"&&Math.floor(a)===a)return a
throw A.ah(A.b4(a,"int"),new Error())},
t(a){if(typeof a=="number"&&Math.floor(a)===a)return a
if(a==null)return a
throw A.ah(A.b4(a,"int?"),new Error())},
tC(a){return typeof a=="number"},
mH(a){if(typeof a=="number")return a
throw A.ah(A.b4(a,"num"),new Error())},
oG(a){if(typeof a=="number")return a
if(a==null)return a
throw A.ah(A.b4(a,"num?"),new Error())},
tF(a){return typeof a=="string"},
aC(a){if(typeof a=="string")return a
throw A.ah(A.b4(a,"String"),new Error())},
da(a){if(typeof a=="string")return a
if(a==null)return a
throw A.ah(A.b4(a,"String?"),new Error())},
t4(a){if(A.oN(a))return a
throw A.ah(A.b4(a,"JSObject"),new Error())},
t5(a){if(a==null)return a
if(A.oN(a))return a
throw A.ah(A.b4(a,"JSObject?"),new Error())},
oV(a,b){var t,s,r
for(t="",s="",r=0;r<a.length;++r,s=", ")t+=s+A.aJ(a[r],b)
return t},
tS(a,b){var t,s,r,q,p,o,n=a.x,m=a.y
if(""===n)return"("+A.oV(m,b)+")"
t=m.length
s=n.split(",")
r=s.length-t
for(q="(",p="",o=0;o<t;++o,p=", "){q+=p
if(r===0)q+="{"
q+=A.aJ(m[o],b)
if(r>=0)q+=" "+s[r];++r}return q+"})"},
oL(a2,a3,a4){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0=", ",a1=null
if(a4!=null){t=a4.length
if(a3==null)a3=A.h([],u.s)
else a1=a3.length
s=a3.length
for(r=t;r>0;--r)B.a.i(a3,"T"+(s+r))
for(q=u.X,p="<",o="",r=0;r<t;++r,o=a0){n=a3.length
m=n-1-r
if(!(m>=0))return A.a(a3,m)
p=p+o+a3[m]
l=a4[r]
k=l.w
if(!(k===2||k===3||k===4||k===5||l===q))p+=" extends "+A.aJ(l,a3)}p+=">"}else p=""
q=a2.x
j=a2.y
i=j.a
h=i.length
g=j.b
f=g.length
e=j.c
d=e.length
c=A.aJ(q,a3)
for(b="",a="",r=0;r<h;++r,a=a0)b+=a+A.aJ(i[r],a3)
if(f>0){b+=a+"["
for(a="",r=0;r<f;++r,a=a0)b+=a+A.aJ(g[r],a3)
b+="]"}if(d>0){b+=a+"{"
for(a="",r=0;r<d;r+=3,a=a0){b+=a
if(e[r+1])b+="required "
b+=A.aJ(e[r+2],a3)+" "+e[r]}b+="}"}if(a1!=null){a3.toString
a3.length=a1}return p+"("+b+") => "+c},
aJ(a,b){var t,s,r,q,p,o,n,m=a.w
if(m===5)return"erased"
if(m===2)return"dynamic"
if(m===3)return"void"
if(m===1)return"Never"
if(m===4)return"any"
if(m===6){t=a.x
s=A.aJ(t,b)
r=t.w
return(r===11||r===12?"("+s+")":s)+"?"}if(m===7)return"FutureOr<"+A.aJ(a.x,b)+">"
if(m===8){q=A.u8(a.x)
p=a.y
return p.length>0?q+("<"+A.oV(p,b)+">"):q}if(m===10)return A.tS(a,b)
if(m===11)return A.oL(a,b,null)
if(m===12)return A.oL(a.x,b,a.y)
if(m===13){o=a.x
n=b.length
o=n-1-o
if(!(o>=0&&o<n))return A.a(b,o)
return b[o]}return"?"},
u8(a){var t=A.pf(a)
if(t!=null)return t
return"minified:"+a},
rm(a,b){var t=a.tR[b]
while(typeof t=="string")t=a.tR[t]
return t},
rl(a,b){var t,s,r,q,p,o=a.eT,n=o[b]
if(n==null)return A.ki(a,b,!1)
else if(typeof n=="number"){t=n
s=A.f_(a,5,"#")
r=A.kl(t)
for(q=0;q<t;++q)r[q]=s
p=A.eZ(a,b,r)
o[b]=p
return p}else return n},
rk(a,b){return A.oj(a.tR,b)},
rj(a,b){return A.oj(a.eT,b)},
ki(a,b,c){var t,s=a.eC,r=s.get(b)
if(r!=null)return r
t=A.oh(a,null,b,!1)
s.set(b,t)
return t},
f0(a,b,c){var t,s,r=b.z
if(r==null)r=b.z=new Map()
t=r.get(c)
if(t!=null)return t
s=A.oh(a,b,c,!0)
r.set(c,s)
return s},
oi(a,b,c){var t,s,r,q=b.Q
if(q==null)q=b.Q=new Map()
t=c.as
s=q.get(t)
if(s!=null)return s
r=A.my(a,b,c.w===9?c.y:[c])
q.set(t,r)
return r},
oh(a,b,c,d){return A.ra(A.r4(a,b,c,d))},
cl(a,b){b.a=A.tt
b.b=A.tu
return b},
f_(a,b,c){var t,s,r=a.eC.get(c)
if(r!=null)return r
t=new A.bc(null,null)
t.w=b
t.as=c
s=A.cl(a,t)
a.eC.set(c,s)
return s},
of(a,b,c){var t,s=b.as+"?",r=a.eC.get(s)
if(r!=null)return r
t=A.rh(a,b,s,c)
a.eC.set(s,t)
return t},
rh(a,b,c,d){var t,s,r
if(d){t=b.w
s=!0
if(!A.df(b))if(!(b===u.P||b===u.T))if(t!==6)s=t===7&&A.dV(b.x)
if(s)return b
else if(t===1)return u.P}r=new A.bc(null,null)
r.w=6
r.x=b
r.as=c
return A.cl(a,r)},
oe(a,b,c){var t,s=b.as+"/",r=a.eC.get(s)
if(r!=null)return r
t=A.rf(a,b,s,c)
a.eC.set(s,t)
return t},
rf(a,b,c,d){var t,s
if(d){t=b.w
if(A.df(b)||b===u.K)return b
else if(t===1)return A.eZ(a,"nq",[b])
else if(b===u.P||b===u.T)return u.gK}s=new A.bc(null,null)
s.w=7
s.x=b
s.as=c
return A.cl(a,s)},
ri(a,b){var t,s,r=""+b+"^",q=a.eC.get(r)
if(q!=null)return q
t=new A.bc(null,null)
t.w=13
t.x=b
t.as=r
s=A.cl(a,t)
a.eC.set(r,s)
return s},
eY(a){var t,s,r,q=a.length
for(t="",s="",r=0;r<q;++r,s=",")t+=s+a[r].as
return t},
re(a){var t,s,r,q,p,o=a.length
for(t="",s="",r=0;r<o;r+=3,s=","){q=a[r]
p=a[r+1]?"!":":"
t+=s+q+p+a[r+2].as}return t},
eZ(a,b,c){var t,s,r,q=b
if(c.length>0)q+="<"+A.eY(c)+">"
t=a.eC.get(q)
if(t!=null)return t
s=new A.bc(null,null)
s.w=8
s.x=b
s.y=c
if(c.length>0)s.c=c[0]
s.as=q
r=A.cl(a,s)
a.eC.set(q,r)
return r},
my(a,b,c){var t,s,r,q,p,o
if(b.w===9){t=b.x
s=b.y.concat(c)}else{s=c
t=b}r=t.as+(";<"+A.eY(s)+">")
q=a.eC.get(r)
if(q!=null)return q
p=new A.bc(null,null)
p.w=9
p.x=t
p.y=s
p.as=r
o=A.cl(a,p)
a.eC.set(r,o)
return o},
og(a,b,c){var t,s,r="+"+(b+"("+A.eY(c)+")"),q=a.eC.get(r)
if(q!=null)return q
t=new A.bc(null,null)
t.w=10
t.x=b
t.y=c
t.as=r
s=A.cl(a,t)
a.eC.set(r,s)
return s},
od(a,b,c){var t,s,r,q,p,o=b.as,n=c.a,m=n.length,l=c.b,k=l.length,j=c.c,i=j.length,h="("+A.eY(n)
if(k>0){t=m>0?",":""
h+=t+"["+A.eY(l)+"]"}if(i>0){t=m>0?",":""
h+=t+"{"+A.re(j)+"}"}s=o+(h+")")
r=a.eC.get(s)
if(r!=null)return r
q=new A.bc(null,null)
q.w=11
q.x=b
q.y=c
q.as=s
p=A.cl(a,q)
a.eC.set(s,p)
return p},
mz(a,b,c,d){var t,s=b.as+("<"+A.eY(c)+">"),r=a.eC.get(s)
if(r!=null)return r
t=A.rg(a,b,c,s,d)
a.eC.set(s,t)
return t},
rg(a,b,c,d,e){var t,s,r,q,p,o,n,m
if(e){t=c.length
s=A.kl(t)
for(r=0,q=0;q<t;++q){p=c[q]
if(p.w===1){s[q]=p;++r}}if(r>0){o=A.db(a,b,s,0)
n=A.dS(a,c,s,0)
return A.mz(a,o,n,c!==n)}}m=new A.bc(null,null)
m.w=12
m.x=b
m.y=c
m.as=d
return A.cl(a,m)},
r4(a,b,c,d){return{u:a,e:b,r:c,s:[],p:0,n:d}},
ra(a){var t,s,r,q,p,o,n,m=a.r,l=a.s
for(t=m.length,s=0;s<t;){r=m.charCodeAt(s)
if(r>=48&&r<=57)s=A.r6(s+1,r,m,l)
else if((((r|32)>>>0)-97&65535)<26||r===95||r===36||r===124)s=A.oa(a,s,m,l,!1)
else if(r===46)s=A.oa(a,s,m,l,!0)
else{++s
switch(r){case 44:break
case 58:l.push(!1)
break
case 33:l.push(!0)
break
case 59:l.push(A.d1(a.u,a.e,l.pop()))
break
case 94:l.push(A.ri(a.u,l.pop()))
break
case 35:l.push(A.f_(a.u,5,"#"))
break
case 64:l.push(A.f_(a.u,2,"@"))
break
case 126:l.push(A.f_(a.u,3,"~"))
break
case 60:l.push(a.p)
a.p=l.length
break
case 62:A.r8(a,l)
break
case 38:A.r7(a,l)
break
case 63:q=a.u
l.push(A.of(q,A.d1(q,a.e,l.pop()),a.n))
break
case 47:q=a.u
l.push(A.oe(q,A.d1(q,a.e,l.pop()),a.n))
break
case 40:l.push(-3)
l.push(a.p)
a.p=l.length
break
case 41:A.r5(a,l)
break
case 91:l.push(a.p)
a.p=l.length
break
case 93:p=l.splice(a.p)
A.ob(a.u,a.e,p)
a.p=l.pop()
l.push(p)
l.push(-1)
break
case 123:l.push(a.p)
a.p=l.length
break
case 125:p=l.splice(a.p)
A.rb(a.u,a.e,p)
a.p=l.pop()
l.push(p)
l.push(-2)
break
case 43:o=m.indexOf("(",s)
l.push(m.substring(s,o))
l.push(-4)
l.push(a.p)
a.p=l.length
s=o+1
break
default:throw"Bad character "+r}}}n=l.pop()
return A.d1(a.u,a.e,n)},
r6(a,b,c,d){var t,s,r=b-48
for(t=c.length;a<t;++a){s=c.charCodeAt(a)
if(!(s>=48&&s<=57))break
r=r*10+(s-48)}d.push(r)
return a},
oa(a,b,c,d,e){var t,s,r,q,p,o,n=b+1
for(t=c.length;n<t;++n){s=c.charCodeAt(n)
if(s===46){if(e)break
e=!0}else{if(!((((s|32)>>>0)-97&65535)<26||s===95||s===36||s===124))r=s>=48&&s<=57
else r=!0
if(!r)break}}q=c.substring(b,n)
if(e){t=a.u
p=a.e
if(p.w===9)p=p.x
o=A.rm(t,p.x)[q]
if(o==null)A.d('No "'+q+'" in "'+A.qE(p)+'"')
d.push(A.f0(t,p,o))}else d.push(q)
return n},
r8(a,b){var t,s=a.u,r=A.o9(a,b),q=b.pop()
if(typeof q=="string")b.push(A.eZ(s,q,r))
else{t=A.d1(s,a.e,q)
switch(t.w){case 11:b.push(A.mz(s,t,r,a.n))
break
default:b.push(A.my(s,t,r))
break}}},
r5(a,b){var t,s,r,q=a.u,p=b.pop(),o=null,n=null
if(typeof p=="number")switch(p){case-1:o=b.pop()
break
case-2:n=b.pop()
break
default:b.push(p)
break}else b.push(p)
t=A.o9(a,b)
p=b.pop()
switch(p){case-3:p=b.pop()
if(o==null)o=q.sEA
if(n==null)n=q.sEA
s=A.d1(q,a.e,p)
r=new A.h8()
r.a=t
r.b=o
r.c=n
b.push(A.od(q,s,r))
return
case-4:b.push(A.og(q,b.pop(),t))
return
default:throw A.b(A.f8("Unexpected state under `()`: "+A.E(p)))}},
r7(a,b){var t=b.pop()
if(0===t){b.push(A.f_(a.u,1,"0&"))
return}if(1===t){b.push(A.f_(a.u,4,"1&"))
return}throw A.b(A.f8("Unexpected extended operation "+A.E(t)))},
o9(a,b){var t=b.splice(a.p)
A.ob(a.u,a.e,t)
a.p=b.pop()
return t},
d1(a,b,c){if(typeof c=="string")return A.eZ(a,c,a.sEA)
else if(typeof c=="number"){b.toString
return A.r9(a,b,c)}else return c},
ob(a,b,c){var t,s=c.length
for(t=0;t<s;++t)c[t]=A.d1(a,b,c[t])},
rb(a,b,c){var t,s=c.length
for(t=2;t<s;t+=3)c[t]=A.d1(a,b,c[t])},
r9(a,b,c){var t,s,r=b.w
if(r===9){if(c===0)return b.x
t=b.y
s=t.length
if(c<=s)return t[c-1]
c-=s
b=b.x
r=b.w}else if(c===0)return b
if(r!==8)throw A.b(A.f8("Indexed base must be an interface type"))
t=b.y
if(c<=t.length)return t[c-1]
throw A.b(A.f8("Bad index "+c+" for "+b.u(0)))},
pa(a,b,c){var t,s=b.d
if(s==null)s=b.d=new Map()
t=s.get(c)
if(t==null){t=A.aj(a,b,null,c,null)
s.set(c,t)}return t},
aj(a,b,c,d,e){var t,s,r,q,p,o,n,m,l,k,j
if(b===d)return!0
if(A.df(d))return!0
t=b.w
if(t===4)return!0
if(A.df(b))return!1
if(b.w===1)return!0
s=t===13
if(s)if(A.aj(a,c[b.x],c,d,e))return!0
r=d.w
q=u.P
if(b===q||b===u.T){if(r===7)return A.aj(a,b,c,d.x,e)
return d===q||d===u.T||r===6}if(d===u.K){if(t===7)return A.aj(a,b.x,c,d,e)
return t!==6}if(t===7){if(!A.aj(a,b.x,c,d,e))return!1
return A.aj(a,A.ml(a,b),c,d,e)}if(t===6)return A.aj(a,q,c,d,e)&&A.aj(a,b.x,c,d,e)
if(r===7){if(A.aj(a,b,c,d.x,e))return!0
return A.aj(a,b,c,A.ml(a,d),e)}if(r===6)return A.aj(a,b,c,q,e)||A.aj(a,b,c,d.x,e)
if(s)return!1
q=t!==11
if((!q||t===12)&&d===u.Z)return!0
p=t===10
if(p&&d===u.lZ)return!0
if(r===12){if(b===u.dY)return!0
if(t!==12)return!1
o=b.y
n=d.y
m=o.length
if(m!==n.length)return!1
c=c==null?o:o.concat(c)
e=e==null?n:n.concat(e)
for(l=0;l<m;++l){k=o[l]
j=n[l]
if(!A.aj(a,k,c,j,e)||!A.aj(a,j,e,k,c))return!1}return A.oM(a,b.x,c,d.x,e)}if(r===11){if(b===u.dY)return!0
if(q)return!1
return A.oM(a,b,c,d,e)}if(t===8){if(r!==8)return!1
return A.tz(a,b,c,d,e)}if(p&&r===10)return A.tE(a,b,c,d,e)
return!1},
oM(a2,a3,a4,a5,a6){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1
if(!A.aj(a2,a3.x,a4,a5.x,a6))return!1
t=a3.y
s=a5.y
r=t.a
q=s.a
p=r.length
o=q.length
if(p>o)return!1
n=o-p
m=t.b
l=s.b
k=m.length
j=l.length
if(p+k<o+j)return!1
for(i=0;i<p;++i){h=r[i]
if(!A.aj(a2,q[i],a6,h,a4))return!1}for(i=0;i<n;++i){h=m[i]
if(!A.aj(a2,q[p+i],a6,h,a4))return!1}for(i=0;i<j;++i){h=m[n+i]
if(!A.aj(a2,l[i],a6,h,a4))return!1}g=t.c
f=s.c
e=g.length
d=f.length
for(c=0,b=0;b<d;b+=3){a=f[b]
for(;;){if(c>=e)return!1
a0=g[c]
c+=3
if(a<a0)return!1
a1=g[c-2]
if(a0<a){if(a1)return!1
continue}h=f[b+1]
if(a1&&!h)return!1
h=g[c-1]
if(!A.aj(a2,f[b+2],a6,h,a4))return!1
break}}while(c<e){if(g[c+1])return!1
c+=3}return!0},
tz(a,b,c,d,e){var t,s,r,q,p,o=b.x,n=d.x
while(o!==n){t=a.tR[o]
if(t==null)return!1
if(typeof t=="string"){o=t
continue}s=t[n]
if(s==null)return!1
r=s.length
q=r>0?new Array(r):v.typeUniverse.sEA
for(p=0;p<r;++p)q[p]=A.f0(a,b,s[p])
return A.oE(a,q,null,c,d.y,e)}return A.oE(a,b.y,null,c,d.y,e)},
oE(a,b,c,d,e,f){var t,s=b.length
for(t=0;t<s;++t)if(!A.aj(a,b[t],d,e[t],f))return!1
return!0},
tE(a,b,c,d,e){var t,s=b.y,r=d.y,q=s.length
if(q!==r.length)return!1
if(b.x!==d.x)return!1
for(t=0;t<q;++t)if(!A.aj(a,s[t],c,r[t],e))return!1
return!0},
dV(a){var t=a.w,s=!0
if(!(a===u.P||a===u.T))if(!A.df(a))if(t!==6)s=t===7&&A.dV(a.x)
return s},
df(a){var t=a.w
return t===2||t===3||t===4||t===5||a===u.X},
oj(a,b){var t,s,r=Object.keys(b),q=r.length
for(t=0;t<q;++t){s=r[t]
a[s]=b[s]}},
kl(a){return a>0?new Array(a):v.typeUniverse.sEA},
bc:function bc(a,b){var _=this
_.a=a
_.b=b
_.r=_.f=_.d=_.c=null
_.w=0
_.as=_.Q=_.z=_.y=_.x=null},
h8:function h8(){this.c=this.b=this.a=null},
hk:function hk(a){this.a=a},
h4:function h4(){},
dO:function dO(a){this.a=a},
oc(a,b,c){return 0},
d4:function d4(a,b){var _=this
_.a=a
_.e=_.d=_.c=_.b=null
_.$ti=b},
ck:function ck(a,b){this.a=a
this.$ti=b},
mj(a,b){return new A.aT(a.k("@<0>").ad(b).k("aT<1,2>"))},
dC(a,b,c){return b.k("@<0>").ad(c).k("iK<1,2>").a(A.p7(a,new A.aT(b.k("@<0>").ad(c).k("aT<1,2>"))))},
m(a,b){return new A.aT(a.k("@<0>").ad(b).k("aT<1,2>"))},
iN(a){return new A.bd(a.k("bd<0>"))},
z(a){return new A.bd(a.k("bd<0>"))},
mk(a,b){return b.k("nG<0>").a(A.uq(a,new A.bd(b.k("bd<0>"))))},
mw(){var t=Object.create(null)
t["<non-identifier-key>"]=t
delete t["<non-identifier-key>"]
return t},
eM(a,b,c){var t=new A.bT(a,b,c.k("bT<0>"))
t.c=a.e
return t},
qn(a,b,c){var t=A.mj(b,c)
a.aB(0,new A.iM(t,b,c))
return t},
aN(a,b,c){var t=A.mj(b,c)
t.C(0,a)
return t},
qo(a,b){var t,s,r=A.iN(b)
for(t=a.length,s=0;s<a.length;a.length===t||(0,A.w)(a),++s)r.i(0,b.a(a[s]))
return r},
bI(a,b){var t=A.iN(b)
t.C(0,a)
return t},
qp(a,b){return B.c.U(a,b)},
iP(a){var t,s
if(A.mU(a))return"{...}"
t=new A.a_("")
try{s={}
B.a.i($.aV,a)
t.a+="{"
s.a=!0
a.aB(0,new A.iQ(s,t))
t.a+="}"}finally{if(0>=$.aV.length)return A.a($.aV,-1)
$.aV.pop()}s=t.a
return s.charCodeAt(0)==0?s:s},
mA(){throw A.b(A.aO("Cannot change an unmodifiable set"))},
tl(a,b){var t=u.W
return J.ma(t.a(a),t.a(b))},
tg(a){if(a.k("e(0,0)").b(A.p4()))return A.p4()
return A.uh()},
nR(a,b,c){var t=a==null?A.tg(c):a
return new A.ey(t,b,c.k("ey<0>"))},
bd:function bd(a){var _=this
_.a=0
_.f=_.e=_.d=_.c=_.b=null
_.r=0
_.$ti=a},
hc:function hc(a){this.a=a
this.c=this.b=null},
bT:function bT(a,b,c){var _=this
_.a=a
_.b=b
_.d=_.c=null
_.$ti=c},
iM:function iM(a,b,c){this.a=a
this.b=b
this.c=c},
J:function J(){},
S:function S(){},
iO:function iO(a){this.a=a},
iQ:function iQ(a,b){this.a=a
this.b=b},
f1:function f1(){},
dD:function dD(){},
eB:function eB(){},
b_:function b_(){},
eU:function eU(){},
hl:function hl(){},
eC:function eC(a,b){this.a=a
this.$ti=b},
bW:function bW(){},
aA:function aA(a,b){var _=this
_.a=a
_.c=_.b=null
_.$ti=b},
be:function be(){},
bA:function bA(){},
eV:function eV(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=null
_.d=c
_.$ti=d},
ey:function ey(a,b,c){var _=this
_.d=null
_.e=a
_.f=b
_.c=_.b=_.a=0
_.$ti=c},
eW:function eW(){},
eX:function eX(){},
dP:function dP(){},
f2:function f2(){},
tO(a,b){var t,s,r,q=null
try{q=JSON.parse(a)}catch(s){t=A.a4(s)
r=A.e4(String(t),null,null)
throw A.b(r)}r=A.lu(q)
return r},
lu(a){var t
if(a==null)return null
if(typeof a!="object")return a
if(!Array.isArray(a))return new A.ha(a,Object.create(null))
for(t=0;t<a.length;++t)a[t]=A.lu(a[t])
return a},
qK(a,b,c,d,e,f,g,h){var t,s,r,q,p,o,n,m,l,k,j=h>>>2,i=3-(h&3)
for(t=b.length,s=a.length,r=f.$flags|0,q=c,p=0;q<d;++q){if(!(q<t))return A.a(b,q)
o=b[q]
p|=o
j=(j<<8|o)&16777215;--i
if(i===0){n=g+1
m=j>>>18&63
if(!(m<s))return A.a(a,m)
r&2&&A.q(f)
l=f.length
if(!(g<l))return A.a(f,g)
f[g]=a.charCodeAt(m)
g=n+1
m=j>>>12&63
if(!(m<s))return A.a(a,m)
if(!(n<l))return A.a(f,n)
f[n]=a.charCodeAt(m)
n=g+1
m=j>>>6&63
if(!(m<s))return A.a(a,m)
if(!(g<l))return A.a(f,g)
f[g]=a.charCodeAt(m)
g=n+1
m=j&63
if(!(m<s))return A.a(a,m)
if(!(n<l))return A.a(f,n)
f[n]=a.charCodeAt(m)
j=0
i=3}}if(p>=0&&p<=255){if(i<3){n=g+1
k=n+1
if(3-i===1){t=j>>>2&63
if(!(t<s))return A.a(a,t)
r&2&&A.q(f)
r=f.length
if(!(g<r))return A.a(f,g)
f[g]=a.charCodeAt(t)
t=j<<4&63
if(!(t<s))return A.a(a,t)
if(!(n<r))return A.a(f,n)
f[n]=a.charCodeAt(t)
g=k+1
if(!(k<r))return A.a(f,k)
f[k]=61
if(!(g<r))return A.a(f,g)
f[g]=61}else{t=j>>>10&63
if(!(t<s))return A.a(a,t)
r&2&&A.q(f)
r=f.length
if(!(g<r))return A.a(f,g)
f[g]=a.charCodeAt(t)
t=j>>>4&63
if(!(t<s))return A.a(a,t)
if(!(n<r))return A.a(f,n)
f[n]=a.charCodeAt(t)
g=k+1
t=j<<2&63
if(!(t<s))return A.a(a,t)
if(!(k<r))return A.a(f,k)
f[k]=a.charCodeAt(t)
if(!(g<r))return A.a(f,g)
f[g]=61}return 0}return(j<<2|3-i)>>>0}for(q=c;q<d;){if(!(q<t))return A.a(b,q)
o=b[q]
if(o>255)break;++q}if(!(q<t))return A.a(b,q)
throw A.b(A.cq(b,"Not a byte value at index "+q+": 0x"+B.c.aX(b[q],16),null))},
nA(a,b,c){return new A.ed(a,b)},
th(a){return a.hW()},
r2(a,b){return new A.jH(a,[],A.ul())},
r3(a,b,c){var t,s=new A.a_(""),r=A.r2(s,b)
r.bU(a)
t=s.a
return t.charCodeAt(0)==0?t:t},
ha:function ha(a,b){this.a=a
this.b=b
this.c=null},
hb:function hb(a){this.a=a},
kh:function kh(){},
dZ:function dZ(){},
hv:function hv(){},
jc:function jc(a){this.a=0
this.b=a},
aX:function aX(){},
fd:function fd(){},
ff:function ff(){},
fi:function fi(a,b,c,d){var _=this
_.a=a
_.c=b
_.d=c
_.e=d},
fh:function fh(a){this.a=a},
ed:function ed(a,b){this.a=a
this.b=b},
fs:function fs(a,b){this.a=a
this.b=b},
fr:function fr(){},
i5:function i5(a){this.b=a},
i4:function i4(a){this.a=a},
jI:function jI(){},
jJ:function jJ(a,b){this.a=a
this.b=b},
jH:function jH(a,b,c){this.c=a
this.a=b
this.b=c},
ft:function ft(){},
i7:function i7(a){this.a=a},
iY:function iY(){},
kk:function kk(a){this.b=0
this.c=a},
qS(a,b){var t=A.qR(a,b)
if(t==null)throw A.b(A.e4("Could not parse BigInt",a,null))
return t},
qO(a,b){var t,s,r=$.aQ(),q=a.length,p=4-q%4
if(p===4)p=0
for(t=0,s=0;s<q;++s){t=t*10+a.charCodeAt(s)-48;++p
if(p===4){r=r.ab(0,$.n_()).I(0,A.eF(t))
t=0
p=0}}if(b)return r.aN(0)
return r},
nX(a){if(48<=a&&a<=57)return a-48
return(a|32)-97+10},
qP(a,b,c){var t,s,r,q,p,o,n,m=a.length,l=m-b,k=B.j.cz(l/4),j=new Uint16Array(k),i=k-1,h=l-i*4
for(t=b,s=0,r=0;r<h;++r,t=q){q=t+1
if(!(t<m))return A.a(a,t)
p=A.nX(a.charCodeAt(t))
if(p>=16)return null
s=s*16+p}o=i-1
if(!(i>=0&&i<k))return A.a(j,i)
j[i]=s
for(;t<m;o=n){for(s=0,r=0;r<4;++r,t=q){q=t+1
if(!(t>=0&&t<m))return A.a(a,t)
p=A.nX(a.charCodeAt(t))
if(p>=16)return null
s=s*16+p}n=o-1
if(!(o>=0&&o<k))return A.a(j,o)
j[o]=s}if(k===1){if(0>=k)return A.a(j,0)
m=j[0]===0}else m=!1
if(m)return $.aQ()
m=A.ay(k,j)
return new A.a7(m===0?!1:c,j,m)},
qR(a,b){var t,s,r,q,p,o
if(a==="")return null
t=$.pv().cE(a)
if(t==null)return null
s=t.b
r=s.length
if(1>=r)return A.a(s,1)
q=s[1]==="-"
if(4>=r)return A.a(s,4)
p=s[4]
o=s[3]
if(5>=r)return A.a(s,5)
if(p!=null)return A.qO(p,q)
if(o!=null)return A.qP(o,2,q)
return null},
ay(a,b){var t,s=b.length
for(;;){if(a>0){t=a-1
if(!(t<s))return A.a(b,t)
t=b[t]===0}else t=!1
if(!t)break;--a}return a},
ms(a,b,c,d){var t,s,r,q=new Uint16Array(d),p=c-b
for(t=a.length,s=0;s<p;++s){r=b+s
if(!(r>=0&&r<t))return A.a(a,r)
r=a[r]
if(!(s<d))return A.a(q,s)
q[s]=r}return q},
nW(a){var t
if(a===0)return $.aQ()
if(a===1)return $.dh()
if(a===2)return $.pw()
if(Math.abs(a)<4294967296)return A.eF(B.c.cP(a))
t=A.qL(a)
return t},
eF(a){var t,s,r,q,p=a<0
if(p){if(a===-9223372036854776e3){t=new Uint16Array(4)
t[3]=32768
s=A.ay(4,t)
return new A.a7(s!==0,t,s)}a=-a}if(a<65536){t=new Uint16Array(1)
t[0]=a
s=A.ay(1,t)
return new A.a7(s===0?!1:p,t,s)}if(a<=4294967295){t=new Uint16Array(2)
t[0]=a&65535
t[1]=B.c.T(a,16)
s=A.ay(2,t)
return new A.a7(s===0?!1:p,t,s)}s=B.c.D(B.c.gbN(a)-1,16)+1
t=new Uint16Array(s)
for(r=0;a!==0;r=q){q=r+1
if(!(r<s))return A.a(t,r)
t[r]=a&65535
a=B.c.D(a,65536)}s=A.ay(s,t)
return new A.a7(s===0?!1:p,t,s)},
qL(a){var t,s,r,q,p,o,n
if(isNaN(a)||a==1/0||a==-1/0)throw A.b(A.au("Value must be finite: "+a,null))
a=Math.floor(a)
if(a===0)return $.aQ()
t=$.pu()
for(s=t.$flags|0,r=0;r<8;++r){s&2&&A.q(t)
t[r]=0}s=J.pH(B.f.gan(t))
s.$flags&2&&A.q(s,13)
s.setFloat64(0,a,!0)
q=(t[7]<<4>>>0)+(t[6]>>>4)-1075
p=new Uint16Array(4)
p[0]=(t[1]<<8>>>0)+t[0]
p[1]=(t[3]<<8>>>0)+t[2]
p[2]=(t[5]<<8>>>0)+t[4]
p[3]=t[6]&15|16
o=new A.a7(!1,p,4)
if(q<0)n=o.aQ(0,-q)
else n=q>0?o.a_(0,q):o
return n},
mt(a,b,c,d){var t,s,r,q,p
if(b===0)return 0
if(c===0&&d===a)return b
for(t=b-1,s=a.length,r=d.$flags|0;t>=0;--t){q=t+c
if(!(t<s))return A.a(a,t)
p=a[t]
r&2&&A.q(d)
if(!(q>=0&&q<d.length))return A.a(d,q)
d[q]=p}for(t=c-1;t>=0;--t){r&2&&A.q(d)
if(!(t<d.length))return A.a(d,t)
d[t]=0}return b+c},
o2(a,b,c,d){var t,s,r,q,p,o,n,m=B.c.D(c,16),l=B.c.L(c,16),k=16-l,j=B.c.a_(1,k)-1
for(t=b-1,s=a.length,r=d.$flags|0,q=0;t>=0;--t){if(!(t<s))return A.a(a,t)
p=a[t]
o=t+m+1
n=B.c.cq(p,k)
r&2&&A.q(d)
if(!(o>=0&&o<d.length))return A.a(d,o)
d[o]=(n|q)>>>0
q=B.c.a_(p&j,l)}r&2&&A.q(d)
if(!(m>=0&&m<d.length))return A.a(d,m)
d[m]=q},
nY(a,b,c,d){var t,s,r,q=B.c.D(c,16)
if(B.c.L(c,16)===0)return A.mt(a,b,q,d)
t=b+q+1
A.o2(a,b,c,d)
for(s=d.$flags|0,r=q;--r,r>=0;){s&2&&A.q(d)
if(!(r<d.length))return A.a(d,r)
d[r]=0}s=t-1
if(!(s>=0&&s<d.length))return A.a(d,s)
if(d[s]===0)t=s
return t},
qQ(a,b,c,d){var t,s,r,q,p,o,n=B.c.D(c,16),m=B.c.L(c,16),l=16-m,k=B.c.a_(1,m)-1,j=a.length
if(!(n>=0&&n<j))return A.a(a,n)
t=B.c.cq(a[n],m)
s=b-n-1
for(r=d.$flags|0,q=0;q<s;++q){p=q+n+1
if(!(p<j))return A.a(a,p)
o=a[p]
p=B.c.a_(o&k,l)
r&2&&A.q(d)
if(!(q<d.length))return A.a(d,q)
d[q]=(p|t)>>>0
t=B.c.cq(o,m)}r&2&&A.q(d)
if(!(s>=0&&s<d.length))return A.a(d,s)
d[s]=t},
jd(a,b,c,d){var t,s,r,q,p=b-d
if(p===0)for(t=b-1,s=a.length,r=c.length;t>=0;--t){if(!(t<s))return A.a(a,t)
q=a[t]
if(!(t<r))return A.a(c,t)
p=q-c[t]
if(p!==0)return p}return p},
qM(a,b,c,d,e){var t,s,r,q,p,o
for(t=a.length,s=c.length,r=e.$flags|0,q=0,p=0;p<d;++p){if(!(p<t))return A.a(a,p)
o=a[p]
if(!(p<s))return A.a(c,p)
q+=o+c[p]
r&2&&A.q(e)
if(!(p<e.length))return A.a(e,p)
e[p]=q&65535
q=q>>>16}for(p=d;p<b;++p){if(!(p>=0&&p<t))return A.a(a,p)
q+=a[p]
r&2&&A.q(e)
if(!(p<e.length))return A.a(e,p)
e[p]=q&65535
q=q>>>16}r&2&&A.q(e)
if(!(b>=0&&b<e.length))return A.a(e,b)
e[b]=q},
fY(a,b,c,d,e){var t,s,r,q,p,o
for(t=a.length,s=c.length,r=e.$flags|0,q=0,p=0;p<d;++p){if(!(p<t))return A.a(a,p)
o=a[p]
if(!(p<s))return A.a(c,p)
q+=o-c[p]
r&2&&A.q(e)
if(!(p<e.length))return A.a(e,p)
e[p]=q&65535
q=0-(B.c.T(q,16)&1)}for(p=d;p<b;++p){if(!(p>=0&&p<t))return A.a(a,p)
q+=a[p]
r&2&&A.q(e)
if(!(p<e.length))return A.a(e,p)
e[p]=q&65535
q=0-(B.c.T(q,16)&1)}},
o3(a,b,c,d,e,f){var t,s,r,q,p,o,n,m,l
if(a===0)return
for(t=b.length,s=d.length,r=d.$flags|0,q=0;--f,f>=0;e=m,c=p){p=c+1
if(!(c<t))return A.a(b,c)
o=b[c]
if(!(e>=0&&e<s))return A.a(d,e)
n=a*o+d[e]+q
m=e+1
r&2&&A.q(d)
d[e]=n&65535
q=B.c.D(n,65536)}for(;q!==0;e=m){if(!(e>=0&&e<s))return A.a(d,e)
l=d[e]+q
m=e+1
r&2&&A.q(d)
d[e]=l&65535
q=B.c.D(l,65536)}},
qN(a,b,c){var t,s,r,q=b.length
if(!(c>=0&&c<q))return A.a(b,c)
t=b[c]
if(t===a)return 65535
s=c-1
if(!(s>=0&&s<q))return A.a(b,s)
r=B.c.V((t<<16|b[s])>>>0,a)
if(r>65535)return 65535
return r},
mT(a,b){var t=A.qz(a,b)
if(t!=null)return t
throw A.b(A.e4(a,null,null))},
bJ(a,b,c,d){var t,s=c?J.nv(a,d):J.nu(a,d)
if(a!==0&&b!=null)for(t=0;t<s.length;++t)s[t]=b
return s},
ae(a,b,c){var t,s=A.h([],c.k("n<0>"))
for(t=J.at(a);t.t();)B.a.i(s,c.a(t.gA()))
if(b)return s
s.$flags=1
return s},
a6(a,b){var t,s
if(Array.isArray(a))return A.h(a.slice(0),b.k("n<0>"))
t=A.h([],b.k("n<0>"))
for(s=J.at(a);s.t();)B.a.i(t,s.gA())
return t},
D(a,b){var t=A.ae(a,!1,b)
t.$flags=3
return t},
ai(a,b,c){var t,s,r,q,p
A.bN(b,"start")
t=c==null
s=!t
if(s){r=c-b
if(r<0)throw A.b(A.ab(c,b,null,"end",null))
if(r===0)return""}if(Array.isArray(a)){q=a
p=q.length
if(t)c=p
return A.nO(b>0||c<p?q.slice(b,c):q)}if(u.hD.b(a))return A.qI(a,b,c)
if(s)a=J.pM(a,c)
if(b>0)a=J.pL(a,b)
t=A.a6(a,u.S)
return A.nO(t)},
qI(a,b,c){var t=a.length
if(b>=t)return""
return A.qB(a,b,c==null||c>t?t:c)},
ch(a,b){return new A.ea(a,A.nz(a,!1,b,!1,!1,""))},
nS(a,b,c){var t=J.at(b)
if(!t.t())return a
if(c.length===0){do a+=A.E(t.gA())
while(t.t())}else{a+=A.E(t.gA())
while(t.t())a=a+c+A.E(t.gA())}return a},
q8(a,b){var t=u.W
return J.ma(t.a(a),t.a(b))},
qa(a,b,c,d,e){var t=A.qC(a,b,c,d,e,0,0,0,!0)
return new A.c0(t==null?new A.hV(a,b,c,d,e,0,0,0).$0():t,0,!0)},
qb(a){var t=Math.abs(a),s=a<0?"-":""
if(t>=1000)return""+a
if(t>=100)return s+"0"+t
if(t>=10)return s+"00"+t
return s+"000"+t},
no(a){if(a>=100)return""+a
if(a>=10)return"0"+a
return"00"+a},
fe(a){if(a>=10)return""+a
return"0"+a},
qd(a,b,c){var t,s
for(t=0;t<19;++t){s=a[t]
if(s.b===b)return s}throw A.b(A.cq(b,"name","No enum value with that name"))},
fg(a){if(typeof a=="number"||A.lA(a)||a==null)return J.cp(a)
if(typeof a=="string")return JSON.stringify(a)
return A.nN(a)},
f8(a){return new A.f7(a)},
au(a,b){return new A.bh(!1,null,b,a)},
cq(a,b,c){return new A.bh(!0,a,b,c)},
fN(a){var t=null
return new A.bM(t,t,!1,t,t,a)},
ab(a,b,c,d,e){return new A.bM(b,c,!0,a,d,"Invalid value")},
nP(a,b,c,d){if(a<b||a>c)throw A.b(A.ab(a,b,c,d,null))
return a},
bO(a,b,c){if(0>a||a>c)throw A.b(A.ab(a,0,c,"start",null))
if(b!=null){if(a>b||b>c)throw A.b(A.ab(b,a,c,"end",null))
return b}return c},
bN(a,b){if(a<0)throw A.b(A.ab(a,0,null,b,null))
return a},
hZ(a,b,c,d,e){return new A.fj(b,!0,a,e,"Index out of range")},
aO(a){return new A.eD(a)},
nU(a){return new A.fU(a)},
mm(a){return new A.cR(a)},
a5(a){return new A.fc(a)},
e4(a,b,c){return new A.c(a,b,c)},
ns(a,b,c){if(a<=0)return new A.cu(c.k("cu<0>"))
if(b==null){if(!c.k("0(e)").b(A.p5()))throw A.b(A.au("Generator must be supplied or element type must allow integers","generator"))
b=A.p5()}return new A.eI(a,b,c.k("eI<0>"))},
qh(a,b,c){var t,s
if(A.mU(a)){if(b==="("&&c===")")return"(...)"
return b+"..."+c}t=A.h([],u.s)
B.a.i($.aV,a)
try{A.tI(a,t)}finally{if(0>=$.aV.length)return A.a($.aV,-1)
$.aV.pop()}s=A.nS(b,u.e7.a(t),", ")+c
return s.charCodeAt(0)==0?s:s},
i1(a,b,c){var t,s
if(A.mU(a))return b+"..."+c
t=new A.a_(b)
B.a.i($.aV,a)
try{s=t
s.a=A.nS(s.a,a,", ")}finally{if(0>=$.aV.length)return A.a($.aV,-1)
$.aV.pop()}t.a+=c
s=t.a
return s.charCodeAt(0)==0?s:s},
qW(a){return A.A(a)},
tI(a,b){var t,s,r,q,p,o,n,m=J.at(a),l=0,k=0
for(;;){if(!(l<80||k<3))break
if(!m.t())return
t=A.E(m.gA())
B.a.i(b,t)
l+=t.length+2;++k}if(!m.t()){if(k<=5)return
if(0>=b.length)return A.a(b,-1)
s=b.pop()
if(0>=b.length)return A.a(b,-1)
r=b.pop()}else{q=m.gA();++k
if(!m.t()){if(k<=4){B.a.i(b,A.E(q))
return}s=A.E(q)
if(0>=b.length)return A.a(b,-1)
r=b.pop()
l+=s.length+2}else{p=m.gA();++k
for(;m.t();q=p,p=o){o=m.gA();++k
if(k>100){for(;;){if(!(l>75&&k>3))break
if(0>=b.length)return A.a(b,-1)
l-=b.pop().length+2;--k}B.a.i(b,"...")
return}}r=A.E(q)
s=A.E(p)
l+=s.length+r.length+4}}if(k>b.length+2){l+=5
n="..."}else n=null
for(;;){if(!(l>80&&b.length>3))break
if(0>=b.length)return A.a(b,-1)
l-=b.pop().length+2
if(n==null){l+=5
n="..."}}if(n!=null)B.a.i(b,n)
B.a.i(b,r)
B.a.i(b,s)},
cf(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r){var t
if(B.d===c){t=J.i(a)
b=J.i(b)
return A.ax(A.j(A.j($.as(),t),b))}if(B.d===d){t=J.i(a)
b=J.i(b)
c=J.i(c)
return A.ax(A.j(A.j(A.j($.as(),t),b),c))}if(B.d===e){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
return A.ax(A.j(A.j(A.j(A.j($.as(),t),b),c),d))}if(B.d===f){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
return A.ax(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e))}if(B.d===g){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f))}if(B.d===h){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g))}if(B.d===i){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
h=J.i(h)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g),h))}if(B.d===j){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
h=J.i(h)
i=J.i(i)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g),h),i))}if(B.d===k){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
h=J.i(h)
i=J.i(i)
j=J.i(j)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g),h),i),j))}if(B.d===l){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
h=J.i(h)
i=J.i(i)
j=J.i(j)
k=J.i(k)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g),h),i),j),k))}if(B.d===m){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
h=J.i(h)
i=J.i(i)
j=J.i(j)
k=J.i(k)
l=J.i(l)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g),h),i),j),k),l))}if(B.d===n){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
h=J.i(h)
i=J.i(i)
j=J.i(j)
k=J.i(k)
l=J.i(l)
m=J.i(m)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g),h),i),j),k),l),m))}if(B.d===o){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
h=J.i(h)
i=J.i(i)
j=J.i(j)
k=J.i(k)
l=J.i(l)
m=J.i(m)
n=J.i(n)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g),h),i),j),k),l),m),n))}if(B.d===p){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
h=J.i(h)
i=J.i(i)
j=J.i(j)
k=J.i(k)
l=J.i(l)
m=J.i(m)
n=J.i(n)
o=J.i(o)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g),h),i),j),k),l),m),n),o))}if(B.d===q){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
h=J.i(h)
i=J.i(i)
j=J.i(j)
k=J.i(k)
l=J.i(l)
m=J.i(m)
n=J.i(n)
o=J.i(o)
p=A.cg(p)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g),h),i),j),k),l),m),n),o),p))}if(B.d===r){t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
h=J.i(h)
i=J.i(i)
j=J.i(j)
k=J.i(k)
l=J.i(l)
m=J.i(m)
n=J.i(n)
o=J.i(o)
p=A.cg(p)
q=J.i(q)
return A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g),h),i),j),k),l),m),n),o),p),q))}t=J.i(a)
b=J.i(b)
c=J.i(c)
d=J.i(d)
e=J.i(e)
f=J.i(f)
g=J.i(g)
h=J.i(h)
i=J.i(i)
j=J.i(j)
k=J.i(k)
l=J.i(l)
m=J.i(m)
n=J.i(n)
o=J.i(o)
p=A.cg(p)
q=J.i(q)
r=J.i(r)
r=A.ax(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j(A.j($.as(),t),b),c),d),e),f),g),h),i),j),k),l),m),n),o),p),q),r))
return r},
qt(a){var t,s,r=$.as()
for(t=a.length,s=0;s<a.length;a.length===t||(0,A.w)(a),++s)r=A.j(r,J.i(a[s]))
return A.ax(r)},
ex(a,b){return new A.eC(A.bI(a,b),b.k("eC<0>"))},
a7:function a7(a,b,c){this.a=a
this.b=b
this.c=c},
je:function je(){},
jf:function jf(){},
hV:function hV(a,b,c,d,e,f,g,h){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h},
c0:function c0(a,b,c){this.a=a
this.b=b
this.c=c},
h3:function h3(){},
Y:function Y(){},
f7:function f7(a){this.a=a},
eA:function eA(){},
bh:function bh(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
bM:function bM(a,b,c,d,e,f){var _=this
_.e=a
_.f=b
_.a=c
_.b=d
_.c=e
_.d=f},
fj:function fj(a,b,c,d,e){var _=this
_.f=a
_.a=b
_.b=c
_.c=d
_.d=e},
eD:function eD(a){this.a=a},
fU:function fU(a){this.a=a},
cR:function cR(a){this.a=a},
fc:function fc(a){this.a=a},
fK:function fK(){},
ez:function ez(){},
jm:function jm(a){this.a=a},
c:function c(a,b,c){this.a=a
this.b=b
this.c=c},
fm:function fm(){},
l:function l(){},
eI:function eI(a,b,c){this.a=a
this.b=b
this.$ti=c},
ar:function ar(a,b,c){this.a=a
this.b=b
this.$ti=c},
es:function es(){},
G:function G(){},
dG:function dG(a){this.a=a},
fO:function fO(a){var _=this
_.a=a
_.c=_.b=0
_.d=-1},
a_:function a_(a){this.a=a},
me(a,b){var t=new A.hY()
t.eD(a,b)
return t},
hY:function hY(){this.a=$
this.b=0
this.c=2147483647},
jb:function jb(){},
lk:function lk(){},
qc(a,b,c,d,e){var t=A.mv(),s=A.mv(),r=A.mv(),q=new Uint16Array(16),p=new Uint32Array(573),o=new Uint8Array(573)
t=new A.hX(a,d,t,s,r,q,p,o)
t.fn(c,b,e)
t.f_(B.R)
return t},
np(a,b,c,d){var t,s=b*2,r=a.length
if(!(s>=0&&s<r))return A.a(a,s)
s=a[s]
t=c*2
if(!(t>=0&&t<r))return A.a(a,t)
t=a[t]
if(s>=t)if(s===t){if(!(b>=0&&b<573))return A.a(d,b)
s=d[b]
if(!(c>=0&&c<573))return A.a(d,c)
s=s<=d[c]}else s=!1
else s=!0
return s},
mv(){return new A.jF()},
r0(a,b,c){var t,s,r,q,p,o,n,m=new Uint16Array(16)
for(t=0,s=1;s<=15;++s){t=t+c[s-1]<<1>>>0
if(!(s<16))return A.a(m,s)
m[s]=t}for(r=a.length,q=0;q<=b;++q){p=q*2
o=p+1
if(!(o<r))return A.a(a,o)
n=a[o]
if(n===0)continue
if(!(n<16))return A.a(m,n)
o=m[n]
if(!(n<16))return A.a(m,n)
m[n]=o+1
o=A.r1(o,n)
a.$flags&2&&A.q(a)
if(!(p<r))return A.a(a,p)
a[p]=o}},
r1(a,b){var t,s=0
do{t=A.aP(a,1)
s=(s|a&1)<<1>>>0
if(--b,b>0){a=t
continue}else break}while(!0)
return A.aP(s,1)},
o7(a){var t,s
if(a<256){t=$.n1()
if(!(a>=0&&a<t.length))return A.a(t,a)
t=t[a]}else{t=$.n1()
s=256+A.aP(a,7)
if(!(s<t.length))return A.a(t,s)
s=t[s]
t=s}return t},
mx(a,b,c,d,e){return new A.k2(a,b,c,d,e)},
aP(a,b){if(a>=0)return B.c.aQ(a,b)
else return B.c.aQ(a,b)+B.c.a8(2,(~b>>>0)+65536&65535)},
cV:function cV(a,b){this.a=a
this.b=b},
hX:function hX(a,b,c,d,e,f,g,h){var _=this
_.a=a
_.b=b
_.c=null
_.e=_.d=0
_.x=_.w=_.r=_.f=$
_.y=2
_.id=_.go=_.fy=_.fx=_.fr=_.dy=_.dx=_.db=_.cy=_.cx=_.CW=_.ch=_.ay=_.ax=_.at=_.as=_.Q=$
_.k1=0
_.p3=_.p2=_.p1=_.ok=_.k4=_.k3=_.k2=$
_.p4=c
_.R8=d
_.RG=e
_.rx=f
_.ry=g
_.x1=_.to=$
_.x2=h
_.ap=_.ao=_.aJ=_.aW=_.R=_.al=_.aP=_.y2=_.y1=_.xr=$},
b2:function b2(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
jF:function jF(){this.c=this.b=this.a=$},
k2:function k2(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
i_:function i_(a,b,c){var _=this
_.a=a
_.b=null
_.c=b
_.d=null
_.e=c
_.f=!1
_.w=_.r=0},
dl:function dl(a,b){this.a=a
this.b=b},
i0(a,b,c,d){var t,s,r,q,p=new A.fk(b)
if(d==null)d=0
A.bN(d,"offset")
if(d<0)d=0
else{t=a.length
if(d>t)d=t}s=a.length-d
if(c==null)c=s
if(c<0||c>s)c=s
r=u.p.b(a)?a:new Uint8Array(A.a0(a))
q=J.dY(B.f.gan(r),r.byteOffset+d,c)
p.b=q
p.d=q.length
return p},
fk:function fk(a){var _=this
_.b=null
_.c=0
_.d=$
_.a=a},
fl:function fl(){},
iT(a,b){var t=b==null?32768:b
return new A.cP(new Uint8Array(t),a)},
cP:function cP(a,b){this.b=0
this.c=a
this.a=b},
eu:function eu(){},
ne(a){var t=new A.hw()
t.eC(a,67108864,33554432,67108864)
return t},
pP(a5){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4=a5.length
if(a4<512||!A.pW(a5))throw A.b(A.nE(A.pe(a5)))
t=A.y(a5)
s=new A.hA(t)
r=new A.hB(t)
q=s.$1(26)
p=s.$1(30)
if(J.k(s.$1(28),65534)){if(!(q===3&&p===9))o=q===4&&p===12
else o=!0
o=!o||!J.k(s.$1(32),6)||!J.k(r.$1(56),4096)}else o=!0
if(o)throw A.b(B.er)
n=B.c.a_(1,p)
m=B.c.V(a4,n)-1
if(m<1)throw A.b(B.hf)
l=new A.hz(m,n)
o=u.t
k=A.h([],o)
j=u.S
i=new A.hx(l,A.z(j),k,m,n)
for(h=0;h<109;++h)i.$1(r.$1(76+h*4))
g=r.$1(68)
f=A.z(j)
j=n/4|0
e=j-1
for(;;){if(!(g!==4294967294&&g!==4294967295))break
if(!f.i(0,g))throw A.b(B.hm)
d=l.$1(g)
for(h=0;h<e;++h)i.$1(r.$1(d+h*4))
g=r.$1(d+n-4)}if(k.length!==r.$1(44)||f.a!==r.$1(72))throw A.b(B.jn)
o=A.h([],o)
for(e=k.length,c=0;c<k.length;k.length===e||(0,A.w)(k),++c){b=k[c]
for(h=0;h<j;++h){a=l.$1(b)
if(typeof a!=="number")return a.I()
o.push(r.$1(a+h*4))}}a0=new A.hy(l,o)
a1=a0.$2(r.$1(48),B.c.V(65536,n/128|0))
o=q===4
if(o&&J.an(a1)!==r.$1(40))throw A.b(B.e0)
for(j=a1.length,c=0;c<a1.length;a1.length===j||(0,A.w)(a1),++c){a2=l.$1(a1[c])
for(h=0;h<n;h+=128){e=a2+h
a=e+66
if(!(a>=0&&a<a4))return A.a(a5,a)
a3=a5[a]
if(a3===2||a3===5)if(!(o&&!J.k(r.$1(e+124),0))){e=r.$1(e+120)
if(typeof e!=="number")return e.M()
e=e>a4}else e=!0
else e=!1
if(e)throw A.b(B.b6)}}a4=r.$1(64)
if(typeof a4!=="number")return a4.M()
if(a4>0&&J.an(a0.$2(r.$1(60),m))!==r.$1(64))throw A.b(B.ii)},
hw:function hw(){this.a=$
this.d=0},
hC:function hC(){},
hD:function hD(){},
hA:function hA(a){this.a=a},
hB:function hB(a){this.a=a},
hz:function hz(a,b){this.a=a
this.b=b},
hx:function hx(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
hy:function hy(a,b){this.a=a
this.b=b},
fH:function fH(a){this.a=a},
cs:function cs(a){this.a=a
this.b=0},
dm:function dm(a){this.a=a
this.b=0},
pW(a){var t
if(a.length<8)return!1
for(t=0;t<8;++t)if(a[t]!==B.N[t])return!1
return!0},
nh(a,b,c,d){var t,s,r,q,p,o,n,m,l,k=A.h([],u.t),j=A.z(u.S),i=b,h=0
try{for(q=a.length;!J.k(i,4294967294);){t=c.h(0,i)
if(t!=null){if(t<0)throw A.b(B.de)
h=t
break}p=i
if(typeof p!=="number")return p.S()
o=!0
if(!(p<0)){p=i
if(typeof p!=="number")return p.b3()
if(!(p>=d)){p=i
if(typeof p!=="number")return p.b3()
p=p>=q||!J.aW(j,i)}else p=o}else p=o
if(p)throw A.b(B.d4)
J.aW(k,i)
i=B.a.h(a,i)}s=J.an(k)-1
for(;;){q=s
if(typeof q!=="number")return q.b3()
if(!(q>=0))break
q=J.di(k,s)
p=h
if(typeof p!=="number")return p.I()
n=p+1
h=n
c.j(0,q,n)
q=s
if(typeof q!=="number")return q.aS()
s=q-1}q=h
return q}catch(m){if(A.a4(m) instanceof A.U){for(q=k,p=q.length,l=0;l<q.length;q.length===p||(0,A.w)(q),++l){r=q[l]
c.j(0,r,-1)}throw m}else throw m}},
pU(a,b,c){var t,s,r,q,p,o,n,m,l,k=u.t,j=A.h([],k),i=u.S,h=a.a,g=B.c.a8(1,b.b),f=B.c.V(h.length,g)-1,e=g/4|0,d=new A.hH(f,A.z(i),j)
for(t=b.Q,s=t.length,r=0;r<t.length;t.length===s||(0,A.w)(t),++r)d.$1(t[r])
q=b.y
p=A.z(i)
i=e-1
for(;;){if(!(q!==4294967294&&q!==4294967295))break
if(q<0||q>=f||!p.i(0,q))throw A.b(B.d3)
o=(q+1)*g
a.bi(o,g)
n=new A.cs(A.B(h,o,o+g))
for(m=0;m<i;++m)d.$1(n.a2())
q=n.a2()}if(j.length!==b.e||p.a!==b.z)throw A.b(B.dm)
A.hI(j,c)
A.hI(p,c)
l=A.h([],k)
for(k=j.length,r=0;r<j.length;j.length===k||(0,A.w)(j),++r){i=(j[r]+1)*g
a.bi(i,g)
n=new A.cs(A.B(h,i,i+g))
for(m=0;m<e;++m)B.a.i(l,n.a2())}return l},
pT(a,b,c,d){var t,s,r,q,p,o,n,m,l,k=a.a,j=B.c.a8(1,b.b),i=A.ng(c,b.f,B.c.V(k.length,j)-1),h=b.a
if(h===4&&i.length!==b.d)throw A.b(B.dc)
A.hI(i,d)
t=new A.b1(A.h([],u.a))
for(s=i.length,r=0;r<i.length;i.length===s||(0,A.w)(i),++r){q=(i[r]+1)*j
a.bi(q,j)
t.i(0,A.B(k,q,q+j))}p=t.aG()
o=A.h([],u.j)
for(k=p.length,n=0,m=0;l=n+128,l<=k;++m,n=l)B.a.i(o,A.pS(p,n,m,h))
if(o.length===0||B.a.gY(o).c!==B.k||B.a.gY(o).e!==4294967295||B.a.gY(o).f!==4294967295||A.bw(o,1,null,u.c).J(0,new A.hG()))throw A.b(B.dh)
return o},
pV(a,b,c,d){var t,s,r,q,p,o,n,m,l,k=b.x
if(k===0)return A.h([],u.t)
t=a.a
s=B.c.a8(1,b.b)
r=A.ng(c,b.w,B.c.V(t.length,s)-1)
if(r.length!==k)throw A.b(B.dg)
A.hI(r,d)
q=A.h([],u.t)
for(k=r.length,p=0;p<r.length;r.length===k||(0,A.w)(r),++p){o=(r[p]+1)*s
a.bi(o,s)
n=new A.cs(A.B(t,o,o+s))
m=s/4|0
for(l=0;l<m;++l)B.a.i(q,n.a2())}return q},
hI(a,b){var t
for(t=J.at(a);t.t();)if(!b.i(0,t.gA()))throw A.b(B.d5)},
ng(a,b,c){var t,s=A.h([],u.t),r=A.z(u.S)
for(t=b;t!==4294967294;){if(t<0||t>=c||t>=a.length)throw A.b(A.f9("Sector "+t+" outside compound allocation"))
if(!r.i(0,t))throw A.b(B.dp)
B.a.i(s,t)
if(!(t>=0&&t<a.length))return A.a(a,t)
t=a[t]}return s},
pS(a4,a5,a6,a7){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0=new A.cs(A.B(a4,a5,a5+128)),a1=a0.bq(64),a2=a0.bc(),a3=a0.el()
a0.el()
t=a0.a2()
s=a0.a2()
r=a0.a2()
q=new Uint8Array(A.a0(a0.bq(16)))
p=a0.a2()
o=new Uint8Array(A.a0(a0.bq(8)))
n=new Uint8Array(A.a0(a0.bq(8)))
m=a0.a2()
l=a0.a2()
k=a0.a2()
if(a7!==3)j=a3===2||a3===5
else j=!1
if(j){if(k>2097151)throw A.b(B.dq)
i=k*4294967296+l}else i=l
h=new A.a_("")
if(a3===1||a3===2||a3===5){if(a2<2||a2>64||(a2&1)===1)throw A.b(A.f9("Invalid directory name length at entry "+a6))
g=a2/2|0
for(j=g-1,f=a1.length,e=0;e<g;++e){d=e*2
if(!(d<f))return A.a(a1,d)
c=a1[d];++d
if(!(d<f))return A.a(a1,d)
b=(c|a1[d]<<8)>>>0
if(e===j){if(b!==0)throw A.b(A.f9("Unterminated directory name at entry "+a6))}else{if(b===0||b===47||b===92||b===58||b===33)throw A.b(A.f9("Invalid directory name at entry "+a6))
d=A.L(b)
h.a+=d}}}j=h.a
switch(a3){case 1:f=B.m
break
case 2:f=B.t
break
case 5:f=B.k
break
default:f=B.b1
break}d=A.oK(o)
c=A.oK(n)
a=B.f.a0(o)
return new A.aR(a6,j.charCodeAt(0)==0?j:j,f,t,s,r,q,p,d,c,a,B.f.a0(n),m,i)},
pX(a){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d
if(a.a.length<512)throw A.b(B.d9)
t=new A.cs(a.hQ(0,512))
s=t.bq(8)
for(r=s.length,q=0;q<8;++q){if(!(q<r))return A.a(s,q)
if(s[q]!==B.N[q])throw A.b(B.dk)}t.cW(t.b+16)
t.bc()
p=t.bc()
o=t.bc()
if(o!==65534)throw A.b(A.f9("Unsupported CFBF byte order 0x"+B.c.aX(o,16)))
n=t.bc()
m=t.bc()
t.cW(t.b+6)
l=t.a2()
k=t.a2()
j=t.a2()
t.a2()
i=t.a2()
h=t.a2()
g=t.a2()
f=t.a2()
e=t.a2()
d=A.h([],u.t)
for(q=0;q<109;++q)B.a.i(d,t.a2())
if(!(p===3&&n===9))r=p===4&&n===12
else r=!0
if(!r||m!==6||i!==4096)throw A.b(B.dd)
return new A.hK(p,n,m,l,k,j,i,h,g,f,e,d)},
f9(a){return new A.U(a)},
oK(a){var t,s,r,q=$.aQ()
for(t=a.length,s=7;s>=0;--s){r=q.a_(0,8)
if(!(s<t))return A.a(a,s)
q=r.by(0,A.nW(a[s]))}t=q.U(0,$.aQ())
if(t===0)return null
t=q.aS(0,A.qS("116444736000000000",null)).V(0,A.nW(10)).cP(0)
r=B.c.L(t,1000)
t=B.c.D(t-r,1000)
if(t<-864e13||t>864e13)A.d(A.ab(t,-864e13,864e13,"millisecondsSinceEpoch",null))
if(t===864e13&&r!==0)A.d(A.cq(r,"microsecond","Time including microseconds is outside valid range"))
return new A.c0(t,r,!0)},
ct:function ct(a,b){this.a=a
this.b=b},
aR:function aR(a,b,c,d,e,f,g,h,i,j,k,l,m,n){var _=this
_.a=a
_.b=b
_.c=c
_.e=d
_.f=e
_.r=f
_.w=g
_.x=h
_.y=i
_.z=j
_.Q=k
_.as=l
_.at=m
_.ax=n},
hE:function hE(a,b,c,d,e,f,g,h,i,j){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j
_.Q=_.z=null},
hJ:function hJ(){},
hF:function hF(a){this.a=a},
hH:function hH(a,b,c){this.a=a
this.b=b
this.c=c},
hG:function hG(){},
hK:function hK(a,b,c,d,e,f,g,h,i,j,k,l){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j
_.z=k
_.Q=l},
U:function U(a){this.a=a},
nl(a){var t=u.cF,s=A.a6(new A.a3(A.h(a.split("/"),u.s),u.dA.a(new A.hP()),t),t.k("l.E"))
if(s.length>128||B.a.J(s,new A.hQ()))throw A.b(A.au("Invalid compound-file path",null))
return s},
nk(a,b,c){var t,s,r,q,p,o,n,m,l=a.d
if(l.a===0){if(!(c<b.length))return A.a(b,c)
b[c].y=4294967295
return}t=A.h([],u.t)
s=A.u(l).k("I<1>")
r=A.a6(new A.I(l,s),s.k("l.E"))
B.a.ac(r,A.ue())
for(s=r.length,q=0;q<r.length;r.length===s||(0,A.w)(r),++q){p=l.h(0,r[q])
o=b.length
n=p.a
m=p.b
B.a.i(b,new A.cW(n,m,p.c,p.e,p.f,p.r,p.w))
B.a.i(t,o)
if(m===B.m)A.nk(p,b,o)}if(!(c<b.length))return A.a(b,c)
b[c].y=A.pY(b,t)},
pY(a,b){var t=b.length
if(t===0)return 4294967295
return new A.hM(b,a).$2(0,t-1)},
q_(a,b){var t,s=A.h([],u.a),r=new A.dm(new A.b1(s))
for(s=a.length,t=0;t<a.length;a.length===s||(0,A.w)(a),++t)A.q1(r,a[t])
return A.mc(r.aG(),A.ni(a.length*128,b))},
q1(a,b){var t,s,r=new Uint8Array(64),q=b.a,p=q.length,o=0,n=0
for(;;){if(!(n<p&&n<31))break
if(!(n<p))return A.a(q,n)
t=q.charCodeAt(n)
s=n*2
if(!(s<64))return A.a(r,s)
r[s]=t&255;++s
if(!(s<64))return A.a(r,s)
r[s]=t>>>8&255
o=n+1
n=o}a.i(0,r)
a.bd((o+1)*2)
switch(b.b.a){case 0:p=0
break
case 1:p=1
break
case 2:p=2
break
case 3:p=5
break
default:p=null}a.em(p)
a.em(1)
a.a3(b.w)
a.a3(b.x)
a.a3(b.y)
a.i(0,b.d)
a.a3(b.e)
a.i(0,b.f)
a.i(0,b.r)
a.a3(b.Q)
p=b.as
if(p>9007199254740991)A.d(A.ab(p,0,9007199254740991,"value",null))
a.a3(B.c.L(p,4294967296))
a.a3(p/4294967296|0)},
nj(a,b){var t,s,r,q=a.length
if(q===0)return new Uint8Array(0)
t=A.ni(q,b/4|0)
q=A.h([],u.a)
s=new A.dm(new A.b1(q))
for(r=0;r<t;++r)s.a3(r<a.length?a[r]:4294967295)
return s.aG()},
pZ(a,b,c){var t,s,r,q,p,o,n=(c/4|0)-1,m=a.length,l=m===0?0:B.c.V(m+n-1,n)
m=A.h([],u.a)
t=new A.dm(new A.b1(m))
for(m=l-1,s=0,r=0;r<l;++r){for(q=0;q<n;++q){p=a.length
if(s<p){o=s+1
if(!(s>=0))return A.a(a,s)
t.a3(a[s])
s=o}else t.a3(4294967295)}t.a3(r===m?4294967294:b+r+1)}return t.aG()},
q2(a,b,c,d,e,f,g,h){var t,s
a.i(0,B.N)
a.i(0,new Uint8Array(16))
a.bd(62)
a.bd(3)
a.bd(65534)
a.bd(9)
a.bd(6)
a.i(0,new Uint8Array(6))
a.a3(0)
a.a3(c)
a.a3(f)
a.a3(0)
a.a3(4096)
a.a3(g)
a.a3(h)
a.a3(e)
a.a3(b)
for(t=0;t<109;++t){s=d.length
if(t<s){if(!(t<s))return A.a(d,t)
s=d[t]}else s=4294967295
a.a3(s)}},
mc(a,b){var t,s=a.length
if(s===b)return a
if(s>b)return A.B(a,0,b)
t=new Uint8Array(b)
B.f.aH(t,0,s,a)
return t},
ni(a,b){var t=B.c.L(a,b)
return t===0?a:a+(b-t)},
q0(a,b,c,d,e,f,g){A.nm(c)
a.e=A.mb(b)
a.f=c
a.r=A.e_(d,f)
a.w=A.e_(e,g)},
nm(a){if(a>4294967295)throw A.b(A.cq(a,"stateBits",null))},
mb(a){if(a.length!==16)throw A.b(A.au("A compound CLSID must have 16 bytes",null))
return B.f.a0(new Uint8Array(A.a0(a)))},
e_(a,b){if(b.length!==8)throw A.b(A.au("A FILETIME must have 8 bytes",null))
return B.f.a0(new Uint8Array(A.a0(b)))},
o8(a){var t=new Uint8Array(16),s=new Uint8Array(8)
return new A.d_(a,B.m,null,A.m(u.N,u.dt),t,s,new Uint8Array(8))},
mJ(a,b){var t
A.aC(a)
A.aC(b)
t=a.length-b.length
if(t!==0)return t
return B.e.U(A.dU(a),A.dU(b))},
hL:function hL(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
hR:function hR(a){this.a=a},
hT:function hT(a,b){this.a=a
this.b=b},
hS:function hS(a,b,c){this.a=a
this.b=b
this.c=c},
hU:function hU(a){this.a=a},
hN:function hN(a){this.a=a},
hO:function hO(a){this.a=a},
hP:function hP(){},
hQ:function hQ(){},
hM:function hM(a,b){this.a=a
this.b=b},
d_:function d_(a,b,c,d,e,f,g){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=0
_.r=f
_.w=g},
cW:function cW(a,b,c,d,e,f,g){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.y=_.x=_.w=4294967295
_.z=!0
_.Q=4294967294
_.at=_.as=0},
mh(a,b){var t=B.f.a0(new Uint8Array(A.a0(a)))
if(a.length!==b.c)A.d(B.fr)
return new A.cB(b,t)},
ql(a,b,c,d,e,f,g,h){var t,s=u.gF
A.V(b,s,u.y)
A.D(d,u.oA)
t=A.D(A.qo(c,A.N(c).c),u.mH)
A.ex(a,s)
t=new A.fv(t,g)
t.eE(a,b,c,d,e,f,g,h)
return t},
x:function x(a,b,c,d,e){var _=this
_.c=a
_.d=b
_.e=c
_.a=d
_.b=e},
bl:function bl(a,b,c){this.c=a
this.a=b
this.b=c},
cB:function cB(a,b){this.a=a
this.b=b},
b7:function b7(a,b){this.a=a
this.b=b},
fv:function fv(a,b){this.c=a
this.w=b},
i9:function i9(){},
tP(a3,a4){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1=A.ne(a3),a2=a1.cN("WordDocument",67108864)
if(a2==null||a2.length<32)throw A.b(B.bn)
t=new A.d5(A.y(a2))
if(t.n(0)===42460)return new A.v(A.ub(a2),!1)
if(t.n(0)!==42476)throw A.b(B.b4)
if(!B.aU.q(0,t.n(2)))throw A.b(B.au)
n=t.n(10)
if((n&33024)!==0)throw A.b(B.Y)
m=t.n(32)
if(m!==14)throw A.b(B.hK)
l=34+m*2
k=t.n(l)
if(k!==22)throw A.b(B.hL)
j=l+2
i=t.p(j)
if(i!==0){t.m(0,i)
t=new A.d5(A.y(A.B(a2,0,i)))}s=t.p(j+12)
h=s
if(typeof h!=="number")return h.M()
if(h>4194304)throw A.b(B.K)
g=j+k*4
f=t.n(g)
if(f<34||f>183)throw A.b(B.bf)
h=g+2
t.m(h,f*8)
e=h+264
r=t.p(e)
q=t.p(e+4)
p=0
for(d=4;d<=10;++d){h=t
c=j+d*4
b=c>h.a.byteLength-4
if(b)A.d(B.b)
a=h.a.getUint32(c,!0)
if(a>4194304)throw A.b(B.aw)
h=p
if(typeof h!=="number")return h.I()
p=h+a}h=s
c=p
if(typeof h!=="number")return h.I()
if(typeof c!=="number")return A.a1(c)
if(h+c>8388608)throw A.b(B.aw)
h=s
c=p
if(typeof h!=="number")return h.I()
if(typeof c!=="number")return A.a1(c)
if(h+c===0)return new A.v("",!0)
o=a1.cM((n&512)!==0?"1Table":"0Table")
if(o==null)throw A.b(B.bp)
if(!J.k(p,0))try{h=t
c=s
b=p
if(typeof c!=="number")return c.I()
if(typeof b!=="number")return A.a1(b)
b=A.dR(A.mP(a2,h,o,r,q,c+b))
return new A.v(b,!0)}catch(a0){if(!(A.a4(a0) instanceof A.c))throw a0}h=A.dR(A.mP(a2,t,o,r,q,s))
c=J.k(p,0)
return new A.v(h,c)},
mP(a7,a8,a9,b0,b1,b2){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5=A.y(a9),a6=new A.d5(a5)
a6.m(b0,b1)
if(b1<5)throw A.b(B.jw)
t=b0+b1
s=a9.length
r=b0
for(;;){if(r<t){if(!(r>=0&&r<s))return A.a(a9,r)
q=a9[r]===1}else q=!1
if(!q)break
if(r+3>t)throw A.b(B.ao)
q=r+1
if(q>=0)p=q>a5.byteLength-2
else p=!0
if(p)A.d(B.b)
r+=3+a5.getUint16(q,!0)
if(r>t)throw A.b(B.ao)}q=r+5
if(q<=t){if(!(r>=0&&r<s))return A.a(a9,r)
s=a9[r]!==2}else s=!0
if(s)throw A.b(B.av)
o=a6.p(r+1)
if(o<16||B.c.L(o-4,12)!==0||q+o!==t)throw A.b(B.at)
n=B.c.D(o-4,12)
if(n>1e5||a6.p(q)!==0)throw A.b(B.aq)
m=q+(n+1)*4
l=new A.a_("")
for(s=a8.a,p=u.t,k=a7.length,j=0,i=0;i<n;i=e){h=q+i*4
if(h>=0)g=h>a5.byteLength-4
else g=!0
if(g)A.d(B.b)
f=a5.getUint32(h,!0)
e=i+1
h=q+e*4
if(h>=0)g=h>a5.byteLength-4
else g=!0
if(g)A.d(B.b)
d=a5.getUint32(h,!0)
if(d<=f||d>2147483647)throw A.b(B.ap)
if(f>=b2)continue
c=(d<b2?d:b2)-f
h=m+i*8+2
if(h>=0)g=h>a5.byteLength-4
else g=!0
if(g)A.d(B.b)
b=a5.getUint32(h,!0)
if((b&2147483648)>>>0!==0)throw A.b(B.b8)
a=(b&1073741824)!==0
a0=b&1073741823
if(a&&(a0&1)===1)throw A.b(B.bh)
a1=a?a0/2|0:a0
h=c*(a?1:2)
if(h<0||a1>s.byteLength-h)A.d(B.b)
if(a)for(a2=0;a2<c;++a2){h=a1+a2
if(!(h<k))return A.a(a7,h)
a3=a7[h]
h=B.ab.h(0,a3)
h=A.L(h==null?a3:h)
l.a+=h}else{h=A.h([],p)
for(a2=0;a2<c;++a2){g=a1+a2*2
a4=g>s.byteLength-2
if(a4)A.d(B.b)
h.push(s.getUint16(g,!0))}h=A.ai(h,0,null)
l.a+=h}j+=c}if(j!==b2)throw A.b(B.ay)
a5=l.a
return a5.charCodeAt(0)==0?a5:a5},
dR(a){var t,s,r,q,p,o=new A.a_(""),n=A.h([],u.u)
for(t=new A.c_(a),s=u.gS,t=new A.aH(t,t.gl(0),s.k("aH<J.E>")),s=s.k("J.E"),r=0,q=!1;t.t();){p=t.d
if(p==null)p=s.a(p)
if(q!==(p>=56320&&p<=57343))throw A.b(B.S)
q=p>=55296&&p<=56319
if(p===19){B.a.i(n,!1);++r}else if(p===20){if(n.length!==0&&!B.a.gK(n)){B.a.j(n,n.length-1,!0);--r}}else if(p===21){p=n.length
if(p!==0){if(0>=p)return A.a(n,-1)
p=!n.pop()}else p=!1
if(p)--r}else if(r===0)switch(p){case 7:case 9:o.a+="\t"
break
case 11:case 12:case 13:case 14:o.a+="\n"
break
case 30:p=A.L(8209)
o.a+=p
break
case 31:p=A.L(173)
o.a+=p
break
default:if(p>=32||p===10){p=A.L(p)
o.a+=p}}}if(q)throw A.b(B.S)
t=o.a
return B.e.aY(t.charCodeAt(0)==0?t:t)},
uG(a){var t,s
if(a.length>67108864)return null
try{t=A.tT(a,new A.kE())
return t}catch(s){t=A.a4(s)
if(t instanceof A.hn)return null
else if(t instanceof A.c)return null
else throw s}},
tT(c5,c6){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8,b9,c0,c1,c2=null,c3={},c4=c5.length
if(c4<1024)return c2
for(a2=0;a2<8;++a2)if(c5[a2]!==B.N[a2])return c2
a3=A.y(c5)
a4=a3.getUint16(30,!0)
if(a4!==9&&a4!==12)return c2
t=B.c.a8(1,a4)
s=t
a5=s
if(typeof a5!=="number")return A.a1(a5)
a6=t
if(typeof a6!=="number")return A.a1(a6)
r=B.j.V(c4-a5,a6)
a5=r
if(typeof a5!=="number")return a5.S()
if(a5<1)return c2
q=A.h([],u.t)
a7=a3.getUint32(44,!0)
a5=u.S
a2=0
for(;;){if(!(a2<109&&a2<a7))break
A:{a8=a3.getUint32(76+a2*4,!0)
a6=r
if(typeof a6!=="number")return A.a1(a6)
if(a8>=a6){a6=t
if(typeof a6!=="number")return a6.V()
J.bg(q,A.bJ(B.j.D(a6,4),4294967295,!1,a5))
break A}a6=s
a9=t
if(typeof a9!=="number")return A.a1(a9)
if(typeof a6!=="number")return a6.I()
b0=a6+a8*a9
b1=0
for(;;){a6=t
if(typeof a6!=="number")return A.a1(a6)
if(!(b1<a6))break
J.aW(q,a3.getUint32(b0+b1,!0))
b1+=4}}++a2}b2=new A.lF(s,t,a3)
c3.a=-1
a8=0
for(;;){a6=r
if(typeof a6!=="number")return A.a1(a6)
if(!(a8<a6&&a8<64))break
if(b2.$1(a8)){c3.a=a8
break}++a8}if(c3.a<0)return c2
b3=J.an(q)!==0
a2=0
for(;;){if(!(a2<109&&a2<a7))break
a8=a3.getUint32(76+a2*4,!0)
if(a8>=J.an(q)||J.di(q,a8)!==4294967293)b3=!1;++a2}if(!b3)J.pJ(q)
a6=s
a9=c3.a
b4=t
if(typeof b4!=="number")return A.a1(b4)
if(typeof a6!=="number")return a6.I()
b5=a6+a9*b4
b6=b5+33554432
b7=A.B(c5,b5,b6<c4?b6:c4)
if(b3){c4=A.oH(c5,q,c3.a,c6,s,33554432,r,t)
b8=c4==null?b7:c4}else b8=b7
p=b8
b9=A.y(p).getUint32(64,!0)
if(b9!==0){if(b9>33554432||b9>J.an(p))return c2
p=A.B(p,0,b9)}o=new A.d5(A.y(p))
try{if((o.n(10)&33024)!==0)return c2
n=o.n(32)
if(!J.k(n,14))return c2
c4=n
if(typeof c4!=="number")return c4.ab()
m=34+c4*2
l=o.n(m)
if(!J.k(l,22))return c2
c4=m
if(typeof c4!=="number")return c4.I()
k=c4+2
c4=k
if(typeof c4!=="number")return c4.I()
j=o.p(c4+12)
if(!J.k(j,0)){c4=j
if(typeof c4!=="number")return c4.M()
c4=c4>4194304}else c4=!0
if(c4)return c2
c4=k
a6=l
if(typeof a6!=="number")return a6.ab()
if(typeof c4!=="number")return c4.I()
i=c4+a6*4
h=o.n(i)
c4=h
if(typeof c4!=="number")return c4.S()
if(!(c4<34)){c4=h
if(typeof c4!=="number")return c4.M()
c4=c4>183}else c4=!0
if(c4)return c2
c4=i
if(typeof c4!=="number")return c4.I()
a6=h
if(typeof a6!=="number")return a6.ab()
o.m(c4+2,a6*8)
a6=i
if(typeof a6!=="number")return a6.I()
g=a6+2+264
f=o.p(g)
a6=g
if(typeof a6!=="number")return a6.I()
e=o.p(a6+4)
c4=e
if(typeof c4!=="number")return c4.S()
a6=!0
if(!(c4<5)){c4=e
if(typeof c4!=="number")return c4.M()
if(!(c4>16777216)){c4=f
a6=e
if(typeof a6!=="number")return A.a1(a6)
if(typeof c4!=="number")return c4.M()
a6=c4>33554432-a6
c4=a6}else c4=a6}else c4=a6
if(c4)return c2
d=A.z(a5)
for(c4=q,a5=c4.length,c0=0;c0<c4.length;c4.length===a5||(0,A.w)(c4),++c0){c=c4[c0]
a6=c
a9=r
if(typeof a6!=="number")return a6.S()
if(typeof a9!=="number")return A.a1(a9)
if(a6<a9)J.aW(d,c)}b=d
a=new A.lE(c3,r,q,b,c5,s,t,f,e,c6)
for(d=a.$0(),c4=d.$ti,d=new A.d4(d.a(),c4.k("d4<1>")),c4=c4.c;d.t();){a5=d.b
a0=a5==null?c4.a(a5):a5
if(a0!=null){a5=a0.length
a6=f
a9=e
if(typeof a6!=="number")return a6.I()
if(typeof a9!=="number")return A.a1(a9)
a9=a5<a6+a9
a5=a9}else a5=!0
if(a5)continue
if(B.f.h(a0,f)!==1&&B.f.h(a0,f)!==2)continue
a5=A.A(e)
a6=A.A(j)
if(++c6.c>4096||a6>8388608-c6.b)A.d(B.ak)
c6.b+=a6
a6=c6.a
if(a5>67108864-a6)A.d(B.ak)
c6.a=a6+a5
try{a1=A.mP(p,o,a0,f,e,j)
a5=A.dR(a1)
return a5}catch(c1){if(A.a4(c1) instanceof A.c)continue
else throw c1}}return c2}catch(c1){if(A.a4(c1) instanceof A.c)return c2
else throw c1}},
oH(a,b,c,d,e,f,g,h){var t,s,r,q,p,o,n=new A.b1(A.h([],u.a)),m=A.z(u.S)
for(t=c;n.gl(0)<f;t=o){if(t>=g||!m.i(0,t))return null
s=e+t*h
r=f-n.gl(0)
q=r<h?r:h
p=d.a
if(q>67108864-p)A.d(B.ak)
d.a=p+q
n.i(0,A.B(a,s,s+q))
p=b.length
if(t<p){if(!(t>=0))return A.a(b,t)
o=b[t]}else o=4294967295
if(o===4294967294)break}return n.aG()},
ub(a7){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4=A.y(a7),a5=new A.d5(a4),a6=a5.n(2)
if(a6<101||a6>105)throw A.b(B.au)
t=a5.n(10)
if((t&256)!==0)throw A.b(B.Y)
s=(t&4096)===0
r=a5.n(20)
q=a5.n(6)
p=r===256
o=!1
if(s)if(!p)if(r===0)o=q>=999&&q!==1033
else o=!0
if(o)throw A.b(B.ih)
n=a5.p(52)
if(n>4194304)throw A.b(B.K)
if(n===0)return""
m=new A.a_("")
l=new A.lN(a5,!s,m,new A.lO(p),a7)
if((t&4)===0){l.$2(a5.p(24),n)
a4=m.a
return A.dR(a4.charCodeAt(0)==0?a4:a4)}k=a5.p(418)
j=a5.p(422)
a5.m(k,j)
i=k+j
s=a7.length
h=k
for(;;){if(h<i){if(!(h>=0&&h<s))return A.a(a7,h)
o=a7[h]===1}else o=!1
if(!o)break
o=h+1
g=o>=0
if(g)f=o>a4.byteLength-2
else f=!0
if(f)A.d(B.b)
if(g)g=o>a4.byteLength-2
else g=!0
if(g)A.d(B.b)
h+=3+a4.getUint16(o,!0)}o=h+5
if(o<=i){if(!(h>=0&&h<s))return A.a(a7,h)
s=a7[h]!==2}else s=!0
if(s)throw A.b(B.av)
e=a5.p(h+1)
if(e<16||B.c.L(e-4,12)!==0||o+e>i)throw A.b(B.at)
d=B.c.D(e-4,12)
if(d>1e5||a5.p(o)!==0)throw A.b(B.aq)
c=o+(d+1)*4
for(b=0,a=0;a<d;a=a1){s=o+a*4
if(s>=0)g=s>a4.byteLength-4
else g=!0
if(g)A.d(B.b)
a0=a4.getUint32(s,!0)
a1=a+1
s=o+a1*4
if(s>=0)g=s>a4.byteLength-4
else g=!0
if(g)A.d(B.b)
a2=a4.getUint32(s,!0)
if(a2<=a0||a2>2147483647)throw A.b(B.ap)
if(a0>=n)continue
a3=(a2<n?a2:n)-a0
s=c+a*8+2
if(s>=0)g=s>a4.byteLength-4
else g=!0
if(g)A.d(B.b)
l.$2(a4.getUint32(s,!0),a3)
b+=a3}if(b!==n)throw A.b(B.ay)
a4=m.a
return A.dR(a4.charCodeAt(0)==0?a4:a4)},
tm(a){var t,s,r,q
if(a.length<128)throw A.b(B.hh)
t=A.y(a)
s=new A.lx(t)
r=new A.ly(t)
q=s.$1(0)
if(q===48689||q===48690)return A.tk(a,s,r)
if(q===42395||q===42396||q===42459)return A.ua(a,s,r)
throw A.b(B.ch)},
tk(a,b,c){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f="\xc7\xfc\xe9\xe2\xe4\xe0\xe5\xe7\xea\xeb\xe8\xef\xee\xec\xc4\xc5\xc9\xe6\xc6\xf4\xf6\xf2\xfb\xf9\xff\xd6\xdc\xa2\xa3\xa5\u20a7\u0192\xe1\xed\xf3\xfa\xf1\xd1\xaa\xba\xbf\u2310\xac\xbd\xbc\xa1\xab\xbb\u2591\u2592\u2593\u2502\u2524\u2561\u2562\u2556\u2555\u2563\u2551\u2557\u255d\u255c\u255b\u2510\u2514\u2534\u252c\u251c\u2500\u253c\u255e\u255f\u255a\u2554\u2569\u2566\u2560\u2550\u256c\u2567\u2568\u2564\u2565\u2559\u2558\u2552\u2553\u256b\u256a\u2518\u250c\u2588\u2584\u258c\u2590\u2580\u03b1\xdf\u0393\u03c0\u03a3\u03c3\xb5\u03c4\u03a6\u0398\u03a9\u03b4\u221e\u03c6\u03b5\u2229\u2261\xb1\u2265\u2264\u2320\u2321\xf7\u2248\xb0\u2219\xb7\u221a\u207f\xb2\u25a0\xa0"
if(!J.k(b.$1(2),0)||!J.k(b.$1(4),43776))throw A.b(B.ch)
t=c.$1(14)
if(t<128||t>a.length)throw A.b(B.iO)
if(t-128>16777216)throw A.b(B.K)
s=A.B(a,128,t)
r=A.tQ(s)
q=A.z(u.o6)
p=A.h([],u.t)
for(o=s.length,n=0;n<o;n=m){m=n
for(;;){l=m<o
if(l){if(!(m>=0))return A.a(s,m)
k=s[m]
k=k!==13&&k!==10}else k=!1
if(!k)break;++m}for(j=n,i=0,h=!1;j<m;++j){if(!(j>=0&&j<o))return A.a(s,j)
g=s[j]
if(g===0)h=!0
if(g<32&&g!==9&&g!==11&&g!==12)++i}if(h||i*4>m-n)q.i(0,B.cf)
else for(j=n;j<m;++j){if(!(j>=0&&j<o))return A.a(s,j)
g=s[j]
if(g<128)k=g
else if(r){k=g-128
if(!(k<128))return A.a(f,k)
k=f.charCodeAt(k)}else{k=B.aR.h(0,g)
if(k==null)k=g}B.a.i(p,k)}if(l){B.a.i(p,13)
if(!(m>=0))return A.a(s,m)
if(s[m]===13){l=m+1
l=l<o&&s[l]===10}else l=!1
m+=l?2:1}}o=A.dR(A.ai(p,0,null))
o=B.e.aY(A.co(o,"\xad",""))
l=A.h([B.a6],u.D)
B.a.C(l,q)
return new A.cc(o,B.F,B.cg,B.P,l)},
tQ(a){var t,s,r,q,p
for(t=a.length,s=0,r=0,q=0;q<t;++q){p=a[q]
if(p<128)continue
if(p<=165||p===225)++s
if(p>=192)++r}return s>r},
ua(a0,a1,a2){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a=a1.$1(10)
if((a&256)!==0)throw A.b(B.Y)
if((a&4)!==0)throw A.b(B.nr)
t=a2.$1(24)
s=a2.$1(28)
if(t<128||t>s||s>a0.length)throw A.b(B.ds)
r=s-t
q=a2.$1(52)
if(q>r||r>16777216)throw A.b(B.fP)
p=a2.$1(56)
o=a2.$1(60)
n=a2.$1(64)
m=q+p+o
l=m+n
k=l+a2.$1(68)
j=A.h([],u.D)
if(k<=r)i=k
else{B.a.i(j,B.a6)
i=q}h=A.h([],u.t)
for(g=n!==0,f=a0.length,e=0;e<i;++e){d=t+e
if(!(d>=0&&d<f))return A.a(a0,d)
c=a0[d]
b=!1
if(c===10)if(e>0){--d
if(!(d>=0))return A.a(a0,d)
d=a0[d]===13}else d=b
else d=b
if(d)continue
if(g&&e>=m&&e<l)continue
if(c<128)d=c
else{d=B.aR.h(0,c)
if(d==null)d=c}B.a.i(h,d)}if(B.a.q(h,1))B.a.i(j,B.cf)
m=A.dR(A.ai(h,0,null))
return new A.cc(B.e.aY(A.co(m,"\xad","")),B.F,B.cg,B.P,j)},
ud(a){var t,s,r,q,p,o,n,m,l,k=a.length
if(k<16)throw A.b(B.jd)
t=A.y(a)
s=t.getUint32(4,!0)
r=a[9]
q=a[10]
if(t.getUint16(12,!0)!==0)throw A.b(B.lH)
if(r!==10||q!==0)throw A.b(B.nq)
if(s<16||s>k)throw A.b(B.jt)
if(k-s>16777216)throw A.b(B.K)
p=A.h([],u.s)
o=A.z(u.o6)
n=new A.a_(B.e.aY(new A.kD(a,p,o,A.z(u.N)).ed(s,k,!1)))
for(k=p.length,m=0;m<k;++m){l=p[m]
if(B.e.ej(l).length===0)continue
n.a=(n.a+="\n\n")+l}k=n.a
k=B.e.aY(A.co(k.charCodeAt(0)==0?k:k,"\xad",""))
p=A.a6(o,o.$ti.c)
return new A.cc(k,B.Z,B.np,B.P,p)},
uc(a,b){var t,s="\xc1\xe1\xc2\xe2\xc4\xe4\xc0\xe0\xc5\xe5\xc6\xe6\xc7\xe7\xc9\xe9\xca\xea\xcb\xeb\xc8\xe8\xcd\xed\xce\xee\xcf\xef\xcc\xec\xd1\xf1\xd3\xf3\xd4\xf4\xd6\xf6\xd2\xf2\xda\xfa\xdb\xfb\xdc\xfc\xd9\xf9\u0178\xff"
if(a===0)return b>=32&&b<=126?b:null
if(a!==1)return null
if(b===23)return 223
if(b<26||b>75)return null
t=b-26
if(!(t>=0&&t<50))return A.a(s,t)
return s.charCodeAt(t)},
up(a,b){var t,s,r,q,p,o,n,m,l,k,j,i,h,g=A.pe(a)
switch(g){case B.F:return A.tm(a)
case B.Z:return A.ud(a)
case B.aF:break
default:throw A.b(A.nE(g))}t=null
try{l=u.S
k=u.A
j=u.s
s=new A.k3(A.qT(a),!0,new A.jk(),A.z(u._),A.m(l,k),A.m(l,k),A.z(l),A.m(l,u.fO),A.m(l,u.aV),A.z(l),A.h([],j),A.h([],u.pl),A.h([],j),A.h([],u.u),A.m(l,l),A.h([],u.t),A.m(l,u.ft),A.m(l,l),A.m(l,u.cA),A.z(l),A.m(l,l),B.o4,A.z(l),A.z(l),A.z(l),A.m(l,u.hN),A.m(l,u.hr),A.h([],u.l),A.h([],u.no),A.h([],u.lO),A.h([],u.iC),A.h([],u.bP),A.h([],u.dc),A.h([],u.ey),A.h([],u.m7),A.m(l,u.H),A.m(u.k,u.ih),A.m(l,u.o),A.m(l,u.f0)).hC()
l=A.uC(s,b)
j=s.e
return new A.cc(l,g,B.nm,j,B.o5)}catch(i){l=A.a4(i)
if(l instanceof A.cC)throw i
else if(l instanceof A.c){r=l
t=r}else if(l instanceof A.U){q=l
t=new A.c(q.a,null,null)}else throw i}try{p=null
o=null
n=A.tP(a,!0)
p=n.a
o=n.b
l=p
l=B.e.aY(A.co(l,"\xad",""))
m=A.h([B.ce],u.D)
if(!o)J.aW(m,B.a6)
return new A.cc(l,g,B.nn,B.P,m)}catch(i){m=A.a4(i)
if(m instanceof A.cC)throw i
else if(!(m instanceof A.c))if(!(m instanceof A.U))throw i}h=A.uG(a)
if(h==null)throw A.b(t)
return new A.cc(B.e.aY(A.co(h,"\xad","")),g,B.no,B.P,B.oE)},
uC(a,b){var t,s,r,q,p=new A.a_(""),o=new A.lX(p,b)
o.$2(a.a,0)
A:for(t=a.f,s=t.length,r=0;r<s;++r){q=t[r]
switch(q.b.a){case 7:case 8:case 9:case 10:case 11:case 12:continue A
default:p.a+="\n\n"
o.$2(q.e,0)}}t=p.a
return B.e.aY(A.co(t.charCodeAt(0)==0?t:t,"\xad",""))},
d5:function d5(a){this.a=a},
hn:function hn(){},
kE:function kE(){this.c=this.b=this.a=0},
lF:function lF(a,b,c){this.a=a
this.b=b
this.c=c},
lE:function lE(a,b,c,d,e,f,g,h,i,j){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j},
lO:function lO(a){this.a=a},
lN:function lN(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
lx:function lx(a){this.a=a},
ly:function ly(a){this.a=a},
kD:function kD(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
cd:function cd(a,b){this.a=a
this.b=b},
bs:function bs(a,b){this.a=a
this.b=b},
cc:function cc(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
lX:function lX(a,b){this.a=a
this.b=b},
nE(a){return new A.fz(a,a===B.aF?"Not a compound document: the compound header is truncated":"Not a compound document: the file is a "+a.c,null,null)},
pe(a){var t,s,r,q,p,o,n="mime-version:",m=a.length
if(m===0)return B.lR
t=new A.m5(a)
if(t.$1(B.N))return B.aF
if(t.$1(B.nT))return B.lL
if(t.$1(B.nM))return B.Z
if(t.$1(B.nQ)||t.$1(B.nR)||t.$1(B.nI)||t.$1(B.nJ)||t.$1(B.nL))return B.F
if(m===162){if(0>=m)return A.a(a,0)
s=a[0]
s=s>0&&s<=54}else s=!1
if(s){if(0>=m)return A.a(a,0)
r=!0
q=1
for(;q<=a[0];++q){if(!(q<m))return A.a(a,q)
if(a[q]<32)r=!1}if(r)return B.lO}if(B.f.ae(a,new A.m4()))return B.lQ
p=A.u5(a)
if(B.e.aR(p,"{\\rtf"))return B.lK
if(B.e.q(p,"%PDF-"))return B.lM
o=p.toLowerCase()
if(!B.e.aR(o,n))m=B.e.q(o,n)&&B.e.q(o,"multipart/related")
else m=!0
if(m)return B.lJ
if(B.e.q(o,"<w:worddocument")||B.e.q(o,"<pkg:package")||B.e.q(o,'progid="word.document"'))return B.lN
m=!0
if(!B.e.aR(o,"<!doctype html"))if(!B.e.aR(o,"<html"))m=B.e.aR(o,"<")&&B.e.q(o,"<html")
if(m)return B.lP
m=A.tK(a)
if(m)return B.lI
return B.lS},
u5(a){var t,s,r,q,p,o=a.length,n=o>=3&&a[0]===239&&a[1]===187&&a[2]===191?3:0,m=n+1024
if(o<m)m=o
if(o>=2){t=a[0]
if(!(t===255&&a[1]===254))t=t===254&&a[1]===255
else t=!0}else t=!1
if(t){if(0>=o)return A.a(a,0)
s=a[0]===255
r=A.h([],u.t)
for(q=2;t=q+1,t<m;q+=2){if(s){if(!(q<o))return A.a(a,q)
p=a[q]
if(!(t<o))return A.a(a,t)
t=(p|a[t]<<8)>>>0}else{if(!(q<o))return A.a(a,q)
p=a[q]
if(!(t<o))return A.a(a,t)
t=(p<<8|a[t])>>>0}B.a.i(r,t)}return B.e.ek(A.ai(r,0,null))}return B.e.ek(B.d_.hp(B.f.aT(a,n,m)))},
tK(a){var t,s,r,q,p=a.length,o=p<4096?p:4096
for(t=0,s=0;s<o;++s){if(!(s<p))return A.a(a,s)
r=a[s]
if(r===0)return!1
if(r>=9)q=r>13&&r<32
else q=!0
if(q)++t}return t*100<=o},
av:function av(a,b,c){this.c=a
this.a=b
this.b=c},
fz:function fz(a,b,c,d){var _=this
_.d=a
_.a=b
_.b=c
_.c=d},
cC:function cC(a,b,c){this.a=a
this.b=b
this.c=c},
dA:function dA(a,b,c,d){var _=this
_.d=a
_.a=b
_.b=c
_.c=d},
m5:function m5(a){this.a=a},
m4:function m4(){},
fB:function fB(a,b,c){this.a=a
this.b=b
this.f=c},
c8:function c8(a,b){this.a=a
this.b=b},
cF:function cF(a,b){this.a=a
this.b=b},
c5:function c5(a,b){this.a=a
this.b=b},
cH:function cH(a,b){this.a=a
this.b=b},
ig:function ig(){},
ei:function ei(){},
iF:function iF(){},
c7:function c7(a,b,c,d,e,f,g){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g},
bm:function bm(a,b,c,d,e,f,g){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.f=e
_.r=f
_.w=g},
bn:function bn(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
b8:function b8(a,b){this.a=a
this.b=b},
ie:function ie(a,b,c){this.a=a
this.f=b
this.r=c},
cE:function cE(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.f=d
_.r=$},
ej:function ej(a,b,c,d,e,f,g,h,i,j){var _=this
_.b=a
_.e=b
_.f=c
_.r=d
_.w=e
_.x=f
_.y=g
_.z=h
_.as=i
_.at=j},
ee:function ee(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.ax=h
_.ay=i
_.ch=j
_.CW=k
_.cx=l
_.cy=m
_.db=n
_.dx=o
_.dy=p
_.fr=q
_.fx=r},
cI:function cI(a,b){this.a=a
this.b=b},
dz:function dz(){},
fw:function fw(a,b){this.b=a
this.c=b},
ef:function ef(a){this.b=a},
em:function em(){},
c3:function c3(a,b){this.a=a
this.b=b},
bG:function bG(a,b){this.a=a
this.b=b},
a8:function a8(){},
fy:function fy(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
tr(a,b){var t,s,r,q,p,o,n,m,l=a.length,k=!0
if(l>=6){if(0>=l)return A.a(a,0)
o=a[0]
if((o&15)===8)if(o>>>4<=7){if(1>=l)return A.a(a,1)
k=a[1]
k=B.c.L((o<<8>>>0)+k,31)!==0||(k&32)!==0}}if(k)throw A.b(B.fo)
l-=4
t=A.i0(A.B(a,2,l),B.C,null,null)
s=new A.h5(b,new Uint8Array(b),B.C)
try{k=s
if(k==null)k=A.iT(B.C,null)
n=new A.i_(t,k,!0)
n.fm()
r=n
if(r.f){k=t
o=k.c
k=k.d
k===$&&A.f()
k=o<k||s.b!==b}else k=!0
if(k)throw A.b(B.hT)
q=s.bW()
p=A.y(a).getUint32(l,!1)
if(A.p8(q,1)!==p)throw A.b(B.ez)
return q}catch(m){if(u.f7.b(A.a4(m)))throw A.b(B.fv)
else throw m}},
tW(a,b,c){var t,s
if(a.length>16777216)throw A.b(B.kc)
t=A.p1(a,b)
s=new A.cY(t,A.y(t))
switch(b.a){case 4:t=A.oW(s)
break
case 5:t=A.tX(s,c)
break
default:t=A.d(A.cq(b,"format","Expected EMF or WMF"))}return t},
oQ(a,b,c,d,e,f,g,h){var t,s,r,q,p,o,n,m,l,k,j=null
a=A.p1(a,d)
t=new A.cY(a,A.y(a))
s=A.tW(a,d,c)
if(f<0||f>8388608)throw A.b(A.cq(f,"maxPreviewCharacters",j))
r=d===B.w?A.tR(t,s.a):j
q=r==null
p=q?j:r.a
if(p==null)p=t
o=q?j:r.b
if(o==null)o=s
n=q?d:B.v
m=n===B.v?A.tf(p,o):j
l=m
if(l==null)l=o.b
if((s.e||!q)&&l.c-l.a>0&&l.d-l.b>0){q=l.c-l.a
m=l.d-l.b
k=new A.hd(p,o,n,l,f,!1,new A.a_(""),A.m(u.S,u.K),A.h([],u.aP),new A.ci(q,m,q,m,0,0,0,0,0,0,1,"evenodd",!1,!1,B.cR,B.cQ,j,0,2,0,j,j,j,j,j,B.ct)).hF()}else k=B.pX
A.D(k.b,u.S)
return new A.ie(l,s.c,k.a)},
tf(a,b){var t,s,r,q,p,o,n,m,l,k,j=null,i=b.a
if(B.a.gY(i).c!==108)return j
if(1>=i.length)return A.a(i,1)
t=i[1]
s=t.b
if(t.a!==70||t.c<44||a.p(s+12)!==726027589||a.n(s+16)!==16385||a.n(s+18)!==1)return j
r=a.B(72)
q=a.B(76)
p=a.B(100)
o=a.B(104)
if(r<=0||q<=0||p<=0||o<=0)return j
i=new A.lv(a)
n=i.$3(24,r,p)
m=i.$3(28,q,o)
l=i.$3(32,r,p)
i=i.$3(36,q,o)
k=new A.bt(n,m,l,i)
l-=n
if(l>0){i-=m
i=i>0&&l<=1e6&&i<=1e6&&Math.abs(n)<=1e6&&Math.abs(m)<=1e6}else i=!1
return i?k:j},
tR(a3,a4){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1=null,a2=B.a.gY(a4)
if(a2.a!==1574||a2.c<44)return a1
s=a2.b
r=a3.p(s+28)
q=a3.p(s+40)
if(r===0||r>=a4.length||q<88||B.c.L(q,4)!==0||q>16777216||q>a3.a.length||q>r*8192||A.bw(a4,r,a1,A.N(a4).c).J(0,new A.lD()))return a1
p=a3.n(s+22)
o=new A.b1(A.h([],u.a))
for(n=a3.a,m=a3.b,l=n.length,k=!0,j=!0,i=0;i<r;++i){if(!(i<a4.length))return A.a(a4,i)
h=a4[i]
if(h.a!==1574||h.c<44)return a1
g=h.b
f=g+32
if(f>l||4>l-f)A.d(B.h)
e=m.getUint32(f,!0)
f=!0
if(e!==0)if(e<=8192)if(e<=q-o.gl(0))if(h.c===44+((e+1&4294967294)>>>0)){d=g+6
if(d>l||2>l-d)A.d(B.h)
if(m.getUint16(d,!0)===15){d=g+8
if(d>l||2>l-d)A.d(B.h)
if(m.getUint16(d,!0)===34+e){d=g+10
if(d>l||4>l-d)A.d(B.h)
if(m.getUint32(d,!0)===1128680791){d=g+14
if(d>l||4>l-d)A.d(B.h)
if(m.getUint32(d,!0)===1){d=g+18
if(d>l||4>l-d)A.d(B.h)
if(m.getUint32(d,!0)===65536){d=g+24
if(d>l||4>l-d)A.d(B.h)
if(m.getUint32(d,!0)===0){d=g+28
if(d>l||4>l-d)A.d(B.h)
if(m.getUint32(d,!0)===r){d=g+36
if(d>l||4>l-d)A.d(B.h)
if(m.getUint32(d,!0)===q-o.gl(0)-e){f=g+40
if(f>l||4>l-f)A.d(B.h)
f=m.getUint32(f,!0)!==q}}}}}}}}}if(f)return a1
f=g+22
if(f>l||2>l-f)A.d(B.h)
c=m.getUint16(f,!0)
k=k&&c===p
if(j)j=i===0||c===0
else j=!1
f=g+44
o.i(0,A.B(n,f,f+e))}if(o.gl(0)!==q)return a1
n=o.aG()
t=new A.cY(n,A.y(n))
b=0
if(k)for(g=0;g<t.a.length;g+=2)b^=t.b.getUint16(g,!0)
if(!k||(b^65535)!==p){if(!j)return a1
for(g=s-18,a=0;g<l;g+=2)a=a+m.getUint16(g,!0)&65535
if(a!==0)return a1}try{n=A.oW(t)
return new A.eS(t,n)}catch(a0){if(A.a4(a0) instanceof A.c)return a1
else throw a0}},
oW(a){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d
a.m(0,88)
t=a.p(4)
s=a.p(52)
r=a.n(56)
if(a.p(0)!==1||t<88||B.c.L(t,4)!==0||a.p(40)!==1179469088||a.p(44)!==65536||a.p(48)!==a.a.length||s<2||s>5e4||r<1||r>4096)throw A.b(B.jp)
a.m(0,t)
q=a.p(60)
p=a.p(64)
if(q>0)o=p<88||p>t||q>B.c.D(t-p,2)
else o=!1
if(o)throw A.b(B.fa)
n=A.h([new A.bV(1,0,t)],u.b_)
for(o=a.a.length,m=a.b,l=t,k=!0,j=!1;l<o;){i=l>=0
if(!i||l>o||8>o-l)A.d(B.h)
if(!i||l>o||4>o-l)A.d(B.h)
h=m.getUint32(l,!0)
g=l+4
if(g<0||g>o||4>o-g)A.d(B.h)
f=m.getUint32(g,!0)
if(f<8||B.c.L(f,4)!==0||h===0||h===1)throw A.b(B.i4)
if(!i||l>o||f>o-l)A.d(B.h)
if(n.length>=5e4)throw A.b(B.bc)
B.a.i(n,new A.bV(h,l,f))
if(B.pm.q(0,h))k=!1
if(h===14){if(f<20||l+f!==o)throw A.b(B.iY)
i=l+8
if(i<0||i>o||4>o-i)A.d(B.h)
e=m.getUint32(i,!0)
i=l+12
if(i<0||i>o||4>o-i)A.d(B.h)
d=m.getUint32(i,!0)
i=l+f-4
if(i<0||i>o||4>o-i)A.d(B.h)
g=!0
if(m.getUint32(i,!0)===f)if(e>0)if(d>=16){i=f-4
i=d>i||e>B.c.D(i-d,4)}else i=g
else i=!1
else i=g
if(i)throw A.b(B.eT)
j=!0}l+=f}if(!j||n.length!==s)throw A.b(B.dK)
return new A.he(n,new A.bt(a.B(8),a.B(12),a.B(16),a.B(20)),k,r,!0)},
p1(a,b){var t,s,r
if(b!==B.w||(a.length&1)===0)return a
t=A.y(a)
s=a.length
r=s>=4&&t.getUint32(0,!0)===2596720087?22:0
if(s<r+18)return a
return t.getUint32(r+6,!0)*2===s-r-1?A.B(a,0,s-1):a},
tX(a,a0){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b
a.m(0,18)
if(a.p(0)===2596720087){a.m(0,40)
for(t=a.b,s=a.a.length,r=0,q=0;q<20;q+=2){if(q>s||2>s-q)A.d(B.h)
r^=t.getUint16(q,!0)}if(r!==a.n(20)||a.n(14)===0)throw A.b(B.iq)
p=new A.bt(a.F(6),a.F(8),a.F(10),a.F(12))
o=22}else{o=0
p=null}n=a.p(o+6)
m=a.n(o+10)
l=a.p(o+12)
t=!0
if(B.ad.q(0,a.n(o)))if(a.n(o+2)===9)if(B.pC.q(0,a.n(o+4))){t=a.a.length-o
t=n!==B.c.D(t,2)||B.c.L(t,2)!==0||m>4096||l<3||l>n}if(t)throw A.b(B.jq)
k=A.h([],u.b_)
j=o+18
for(t=a.a.length,s=a.b,i=!0,h=!1,g=0;j<t;){f=j>=0
if(!f||j>t||6>t-j)A.d(B.h)
if(!f||j>t||4>t-j)A.d(B.h)
e=s.getUint32(j,!0)
f=j+4
if(f<0||f>t||2>t-f)A.d(B.h)
d=s.getUint16(f,!0)
if(e<3||e>B.c.D(t-j,2))throw A.b(B.ju)
if(k.length>=5e4)throw A.b(B.bc)
c=e*2
B.a.i(k,new A.bV(d,j,c))
if(e>g)g=e
if(d===1574)i=!1
if(d===0){if(c!==6||j+c!==t)throw A.b(B.jS)
h=!0}j+=c}if(!h||g>l)throw A.b(B.ep)
b=p==null?A.ts(a,k):p
t=b==null
s=t?B.ns:b
return new A.he(k,s,i,m,!t)},
ts(a,b){var t,s,r,q,p,o,n,m,l={}
l.a=1
l.b=l.c=null
t=new A.lz(l)
for(s=b.length,r=a.a,q=0;q<b.length;b.length===s||(0,A.w)(b),++q){p=b[q]
o=p.b
o=A.B(r,o,o+p.c)
n=A.y(o)
switch(p.a){case 259:m=!0
o=o.length
o=6>o||2>o-6
if(o)A.d(B.h)
l.a=n.getInt16(6,!0)
break
case 524:m=!0
m=o.length
m=6>m||2>m-6
if(m)A.d(B.h)
l.b=n.getInt16(6,!0)
m=!0
o=o.length
o=8>o||2>o-8
if(o)A.d(B.h)
l.c=n.getInt16(8,!0)
break
case 523:case 527:n=!0
o=o.length
o=6>o||4>o-6
if(o)A.d(B.h)
break
case 30:case 295:case 525:case 526:case 529:return null
case 258:case 260:case 262:case 301:case 496:case 513:case 521:case 762:case 764:break
default:return t.$0()}}return t.$0()},
hW:function hW(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
h5:function h5(a,b,c){var _=this
_.e=a
_.b=0
_.c=b
_.a=c},
lv:function lv(a){this.a=a},
lD:function lD(){},
bV:function bV(a,b,c){this.a=a
this.b=b
this.c=c},
he:function he(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
lz:function lz(a){this.a=a},
cY:function cY(a,b){this.a=a
this.b=b},
dK:function dK(a,b){this.a=a
this.b=b},
dQ:function dQ(a){this.a=a},
cZ:function cZ(a,b,c){this.a=a
this.b=b
this.c=c},
cX:function cX(a,b){this.a=a
this.b=b},
eO:function eO(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
ci:function ci(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s,t,a0,a1,a2,a3,a4,a5){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j
_.z=k
_.Q=l
_.as=m
_.at=n
_.ax=o
_.ay=p
_.ch=q
_.CW=r
_.cx=s
_.cy=t
_.db=a0
_.dx=a1
_.dy=a2
_.fr=a3
_.fx=a4
_.fy=a5},
hd:function hd(a,b,c,d,e,f,g,h,i,j){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=$
_.y=i
_.z=j
_.at=_.as=_.Q=0
_.ay=_.ax=null
_.cy=_.cx=_.CW=_.ch=!1
_.db=0
_.dy=_.dx=!1},
jL:function jL(){},
jN:function jN(a){this.a=a},
jK:function jK(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
jM:function jM(a){this.a=a},
jO:function jO(){},
qm(a){var t=new A.iv(A.h([],u.n))
t.eH(a)
return t},
uH(a3,a4){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2=a3.z
if(a4==null)return a2
t=new A.m0(a3)
s=new A.m1(a3)
r=new A.m2(a3)
q=a2.c
p=!q&&a2.d==null&&r.$1(B.bR)
o=new A.m3()
n=new A.m_()
m=s.$3(B.bF,a2.a,a4.a)
l=s.$3(B.bG,a2.b,a4.b)
if(p)q=a4.c
k=p?a4.d:a2.d
j=s.$3(B.bM,a2.e,a4.e)
i=s.$3(B.bN,a2.f,a4.f)
h=s.$3(B.bO,a2.r,a4.r)
g=s.$3(B.bP,a2.w,a4.w)
s=s.$3(B.bQ,a2.x,a4.x)
f=a2.y
if(f==null)f=a4.y
e=o.$1(a2)
o=e==null?o.$1(a4):e
e=n.$1(a2)
n=e==null?n.$1(a4):e
e=a2.z
e=e==null?null:e.c
if(e==null){e=a4.z
e=e==null?null:e.c}d=u.S
c=t.$1$3(B.bH,a2.Q,a4.Q,d)
b=a2.as
if(b===0&&r.$1(B.bT))b=a4.as
a=u.N
a0=t.$1$3(B.bI,a2.at,a4.at,a)
a=t.$1$3(B.bJ,a2.ax,a4.ax,a)
a1=a2.ay
r=a1===B.ci&&r.$1(B.bS)?a4.ay:a1
return A.nC(g,m,a0,i,f,c,s,a,l,b,t.$1$3(B.bK,a2.ch,a4.ch,d),new A.el(o,n,e),h,t.$1$3(B.bL,a2.CW,a4.CW,d),j,q,k,r)},
nF(a){var t=u.S
t=new A.ih(A.m(t,u.H),A.m(t,u.ou),new A.ec(u.mT),A.z(t),A.z(u.k))
t.eF(a)
return t},
tJ(a,b){var t,s,r,q,p,o,n,m,l,k=null
if(b==="decimal")return""+a
if(b==="decimalZero")return B.e.bb(B.c.u(a),2,"0")
if(b==="upperLetter"||b==="lowerLetter"){if(a<1)return k
t=a-1
s=B.c.D(t,26)+1
if(s>1024)return k
r=b==="lowerLetter"?97:65
return B.e.ab(A.L(r+B.c.L(t,26)),s)}if(b!=="upperRoman"&&b!=="lowerRoman")return k
if(a<1||a>3999)return k
q=new A.a_("")
for(p=a,o=0;o<13;++o){t=B.oB[o]
n=t.a
m=t.b
while(p>=n){q.a+=m
p-=n}}t=q.a
l=t.charCodeAt(0)==0?t:t
return b==="lowerRoman"?l.toLowerCase():l},
iv:function iv(a){this.a=a},
iw:function iw(){},
m0:function m0(a){this.a=a},
m1:function m1(a){this.a=a},
m2:function m2(a){this.a=a},
m3:function m3(){},
m_:function m_(){},
ih:function ih(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=0},
ii:function ii(a){this.a=a},
ij:function ij(a){this.a=a},
ik:function ik(){},
il:function il(){},
im:function im(){},
io:function io(){},
is:function is(a){this.a=a},
it:function it(a,b){this.a=a
this.b=b},
ip:function ip(){},
iq:function iq(){},
ir:function ir(){},
fD:function fD(a,b,c,d,e){var _=this
_.b=a
_.c=b
_.e=c
_.f=d
_.r=e},
iD:function iD(a){this.a=a},
dw:function dw(){this.b=this.a=$},
h_:function h_(a,b){this.a=a
this.b=b},
td(a){if(a==null)return null
if(a.length>16777216)throw A.b(B.h9)
return B.f.a0(new Uint8Array(A.a0(a)))},
bt:function bt(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
dx:function dx(){},
b9:function b9(){},
eh:function eh(){},
fA:function fA(a,b){this.c=a
this.d=b},
ix:function ix(a){this.b=a},
iy:function iy(a,b,c){this.a=a
this.b=b
this.f=c},
iz:function iz(a){this.b=a},
mi:function mi(){},
iA:function iA(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.r=d
_.ay=e},
ek:function ek(a,b,c,d,e,f){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f},
uP(a){var t=31680,s=new A.m6()
s.$4(a.f,144,t,"page width")
s.$4(a.r,144,t,"page height")
s.$4(a.w,-31665,31665,"top margin")
s.$4(a.x,-31665,31665,"bottom margin")
s.$4(a.y,0,t,"left margin")
s.$4(a.z,0,t,"right margin")
s.$4(a.as,0,t,"header distance")
s.$4(a.at,0,t,"footer distance")
s.$4(a.ax,0,t,"column spacing")
s.$4(a.Q,0,65535,"gutter")},
m6:function m6(){},
nD(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s,t){return new A.ib(a,t,q)},
nC(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r){return new A.cA(b,i,p,q,o,d,m,a,g,e,l,f,j,c,h,r,k,n)},
Q:function Q(a,b){this.a=a
this.b=b},
bE:function bE(a,b){this.a=a
this.b=b},
dB:function dB(a,b){this.a=a
this.b=b},
bH:function bH(a,b){this.a=a
this.b=b},
id:function id(){},
ib:function ib(a,b,c){this.a=a
this.e=b
this.f=c},
eg:function eg(){},
aq:function aq(a,b){this.a=a
this.b=b},
cD:function cD(a,b){this.a=a
this.b=b},
aZ:function aZ(a,b,c,d,e,f,g,h){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.w=g
_.x=h},
dv:function dv(a,b,c,d,e,f){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f},
du:function du(a,b,c,d,e,f,g,h,i,j,k){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j
_.z=k},
i8:function i8(a){this.b=a},
ce:function ce(a,b,c,d,e,f,g){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.r=f
_.x=g},
aM:function aM(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
cy:function cy(a,b){this.b=a
this.c=b},
fx:function fx(){},
c6:function c6(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j
_.z=k
_.Q=l
_.as=m
_.at=n
_.ax=o
_.ay=p
_.ch=q},
ia:function ia(a){this.a=a},
cG:function cG(a,b){this.a=a
this.b=b},
a2:function a2(a,b){this.a=a
this.b=b},
aY:function aY(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
bF:function bF(a,b,c,d,e,f,g,h,i,j,k,l,m){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j
_.z=k
_.Q=l
_.as=m},
ao:function ao(){},
aa:function aa(a,b,c,d,e,f,g){var _=this
_.c=a
_.d=b
_.e=c
_.f=d
_.r=e
_.a=f
_.b=g},
aF:function aF(a,b,c,d,e,f){var _=this
_.c=a
_.d=b
_.e=c
_.f=d
_.a=e
_.b=f},
aU:function aU(a,b,c,d,e,f,g,h,i,j,k,l,m,n){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j
_.z=k
_.Q=l
_.as=m
_.at=n},
iI:function iI(a){this.c=a},
fF:function fF(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.f=e},
br:function br(a,b,c,d,e,f,g,h,i){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i},
bo:function bo(a,b){this.a=a
this.b=b},
bp:function bp(a,b){this.a=a
this.b=b},
bq:function bq(a,b,c){this.a=a
this.b=b
this.c=c},
ap:function ap(a,b){this.a=a
this.b=b},
bk:function bk(a,b,c,d,e,f,g){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g},
cJ:function cJ(a,b,c){this.a=a
this.c=b
this.d=c},
fE:function fE(a,b,c){this.a=a
this.b=b
this.c=c},
iG:function iG(){},
c9:function c9(a,b,c,d,e,f,g,h,i,j){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.y=h
_.z=i
_.Q=j},
fu:function fu(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
iB:function iB(a){this.c=a},
iu:function iu(){},
iC:function iC(a,b,c,d,e,f){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f},
el:function el(a,b,c){this.a=a
this.b=b
this.c=c},
cA:function cA(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j
_.z=k
_.Q=l
_.as=m
_.at=n
_.ax=o
_.ay=p
_.ch=q
_.CW=r},
fC:function fC(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s){var _=this
_.a=a
_.b=b
_.d=c
_.e=d
_.f=e
_.r=f
_.w=g
_.x=h
_.y=i
_.z=j
_.Q=k
_.as=l
_.at=m
_.ax=n
_.ay=o
_.ch=p
_.CW=q
_.cx=r
_.cy=s},
dy:function dy(a,b,c,d,e,f,g,h,i,j,k){var _=this
_.e=a
_.f=b
_.r=c
_.w=d
_.x=e
_.y=f
_.z=g
_.Q=h
_.as=i
_.at=j
_.ax=k},
iE:function iE(){},
ad:function ad(a,b){this.a=a
this.b=b},
aG:function aG(a,b){this.a=a
this.b=b},
cz:function cz(a,b){this.a=a
this.b=b},
cK:function cK(a,b){this.a=a
this.b=b},
iH:function iH(){},
c4:function c4(a,b){this.a=a
this.b=b},
cb:function cb(a,b){this.a=a
this.b=b},
iJ:function iJ(a){this.a=a},
aw:function aw(a,b,c,d,e,f,g,h,i){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i},
O:function O(a,b){this.a=a
this.b=b},
Z:function Z(a,b){this.a=a
this.b=b},
fG:function fG(){},
ca:function ca(a,b,c,d,e,f,g){var _=this
_.a=a
_.c=b
_.d=c
_.e=d
_.f=e
_.r=f
_.x=g},
qT(a){var t=new A.jg(B.lD,A.h([],u.jb),A.h([],u.a))
t.eK(a)
return t},
rn(a7,a8,a9){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6=a7.c
a6===$&&A.f()
a6=a6.N(0,a8,a9)
t=new A.M(a6,A.y(a6))
a6=a7.z
a6===$&&A.f()
s=154+a6*8
r=a7.b
r===$&&A.f()
q=r.n(s)
r=a7.b
p=s+2
r.m(p,q*2)
o=q===0
n=o?null:r.n(p)
A:{r=n==null
if(r){p=0
break A}if(217===n||257===n||268===n){p=2
break A}if(274===n){p=5
break A}p=null
break A}m=a7.d
m===$&&A.f()
l=m===193&&a6===108&&q===4&&n===195&&a9===544
k=p==null
if(!(k&&!l))k=!k&&q<p
else k=!0
if(k)throw A.b(B.fg)
j=A.h([],u.id)
k=!l
if(!k||q!==p)B.a.i(j,B.lC)
if(o)i=a9===84||a9===88
else i=!1
B:{r=!r
if(!r||195===n){p=500
break B}if(217===n){p=544
break B}if(257===n){p=594
break B}if(268===n){p=616
break B}p=674
break B}if(!i&&a9<p)throw A.b(B.en)
if(i)B.a.i(j,B.lx)
h=A.h([A.mh(t.N(0,8,2),B.kx)],u.lI)
if(a9>=88)h.push(A.mh(t.N(0,84,4),B.kz))
g=o&&m===257&&a6===136&&a9===610
f=r&&k||g
if(f)B.a.i(h,A.mh(t.N(0,508,32),B.ky))
e=f&&(t.p(84)&4294966783)>>>0===(t.p(508)&4294966783)>>>0
if(g)B.a.i(j,e?B.ly:B.lA)
else{if(a9>p)a6=!(n===274&&B.p5.q(0,a9))
else a6=!1
if(a6)B.a.i(j,B.lB)}d=g&&e&&(t.n(8)&65023)===0&&(t.n(84)&65023)===8192
a6=u.gF
c=A.m(a6,u.y)
b=A.z(a6)
for(a6=u.u,r=!e,a=0;a<61;++a){a0=B.oD[a]
if(g&&r&&a0.c>0)continue
a1=A.h([],a6)
for(p=h.length,o=a0.e,k=a0.d,a2=a0.c*4+(k/8|0),a3=0;a3<h.length;h.length===p||(0,A.w)(h),++a3){a4=h[a3].b
if(a2>=a4.length)continue
a4=(a4[a2]&B.c.a8(1,B.c.L(k,8)))===0
a5=!a4
B.a.i(a1,o?a4:a5)}if(a1.length===0)continue
if(B.a.J(a1,new A.km(a1))){B.a.i(j,B.lz)
if(d&&a0===B.bA)c.j(0,a0,B.a.gK(a1))
else b.i(0,a0)}else c.j(0,a0,B.a.gY(a1))}return A.ql(b,c,j,h,a9,a8,n,m)},
tb(a4,a5,a6,a7){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3
a4.m(0,1)
t=a4.a
s=t.length
if(0>=s)return A.a(t,0)
r=t[0]
if(r>64||J.an(a5)>64)throw A.b(B.j1)
q=u.t
p=A.h([],q)
o=A.h([],q)
for(q=a4.b,n=s-2,m=!a6,l=1+r*2,k=0;k<r;++k){j=k*2
i=1+j
h=i>n
if(h)A.d(B.b)
g=q.getInt16(i,!0)
i=!0
if(g<=31680)if(!(m&&g<-31680))i=k!==0&&g<B.a.gK(p)
if(i)throw A.b(B.fL)
if(a6){j=l+j
i=j>n
if(i)A.d(B.b)
f=q.getInt16(j,!0)}else f=25
if(f>31681)throw A.b(B.jV)
B.a.i(p,g)
B.a.i(o,f<25?25:f)}e=1+r*(a6?4:2)
d=e+1
a4.m(e,1)
if(!(e<s))return A.a(t,e)
c=t[e]
if(c>64||s!==d+c*3)throw A.b(B.hq)
m=u.kE
b=A.m(u.S,m)
for(l=J.at(a5);l.t();){j=l.gA()
i=j.a
k=0
for(;;){if(!(k<r)){a=!1
break}if(++a7.b>2e6)A.d(B.u)
if(!(k<p.length))return A.a(p,k)
h=p[k]
if(!(k<o.length))return A.a(o,k)
if(Math.abs(i-h)<=o[k]){a=!0
break}++k}if(!a)b.j(0,i,j)}for(l=d+c*2,j=s-1,a0=null,k=0;k<c;++k,a0=g){if(++a7.b>2e6)A.d(B.u)
i=d+k*2
h=i>n
if(h)A.d(B.b)
g=q.getInt16(i,!0)
i=l+k
h=i>j
if(h)A.d(B.b)
if(!(i<s))return A.a(t,i)
a1=t[i]
a2=a1&7
a3=a1>>>3&7
i=!0
if(g>=-31680)if(g<=31680)if(!(a0!=null&&g<a0))if(B.pc.q(0,a2))i=a2!==4&&a3===6
if(i)throw A.b(B.fN)
i=a2===6?5:a2
if(!(i<6))return A.a(B.cI,i)
i=B.cI[i]
if(a2===4||a3===7)h=B.aI
else{if(!(a3<6))return A.a(B.cs,a3)
h=B.cs[a3]}b.j(0,g,new A.bq(g,i,h))}if(b.a>64)throw A.b(B.jz)
t=b.$ti.k("ba<2>")
t=A.a6(new A.ba(b,t),t.k("l.E"))
B.a.ac(t,new A.lr())
return A.D(t,m)},
mM(a,b,c){var t,s,r,q,p,o=c?2:10
if(a.a.length!==o)throw A.b(B.dS)
t=c?a.n(0):0
if(c&&t===65535)return B.me
s=c?t>>>10:a.n(8)
if(s>25)o=!(s>=35&&s<=61)&&s!==65535
else o=!1
if(o)throw A.b(B.fj)
r=B.oM.h(0,s)
if(c)q=A.mK(t&31)
else{o=a.N(0,0,4)
q=A.ls(new A.M(o,A.y(o)))}if(c)p=A.mK(t>>>5&31)
else{o=a.N(0,4,4)
p=A.ls(new A.M(o,A.y(o)))}if(!c&&s===0&&a.p(0)===4294967295&&a.p(4)===4294967295)r="nil"
if(r==null)b.i(0,B.i)
return new A.cJ(r,q,p)},
oR(a,b){var t,s,r,q,p,o=a.a,n=o.length
if(n!==(b?4:8))throw A.b(B.dT)
t=b?0:4
a.m(t,1)
if(!(t<n))return A.a(o,t)
s=o[t]
t=b?1:5
a.m(t,1)
if(!(t<n))return A.a(o,t)
r=o[t]
if(r===255)return null
q=B.oG.h(0,r)
if(q!=null)if(b)t=r===26||r===27
else t=!1
else t=!0
if(t)throw A.b(B.h3)
t=b?3:6
a.m(t,1)
if(!(t<n))return A.a(o,t)
p=o[t]
n=s<2?2:s
if(b){a.m(2,1)
o=A.mK(o[2])}else o=A.ls(a)
return new A.bk(q,r,n,o,p&31,(p&32)!==0,(p&64)!==0)},
oC(a,b,c,d,e,a0,a1){var t,s,r,q,p,o,n,m,l,k,j,i,h="cellShading",g="cellShadingRaw",f=a0?2:10
if(a0)t=63
else t=e===44?19:22
s=a.a
r=s.length
if(B.c.L(r,f)!==0||B.c.V(r,f)>t)throw A.b(B.jc)
q=u.S
p=u.jn
o=A.m(q,p)
n=u.dI
m=n.a(b.h(0,h))
if(m!=null)o.C(0,m)
m=A.m(q,p)
n=n.a(b.h(0,g))
if(n!=null)m.C(0,n)
for(l=B.c.V(r,f),r-=f,k=0;k<l;++k){if(++c.b>2e6)A.d(B.u)
n=k*f
j=n>r
if(j)A.d(B.b)
n=A.B(s,n,n+f)
i=A.mM(new A.M(n,A.y(n)),d,a0)
if(a1&&i.a==="nil")d.i(0,B.i)
n=e+k
o.j(0,n,i)
if(a1)m.j(0,n,i)}for(;l<t;++l){s=e+l
o.Z(0,s)
if(a1)m.Z(0,s)}b.j(0,h,A.V(o,q,p))
if(a1)b.j(0,g,A.V(m,q,p))},
rq(a,b){var t,s,r,q,p,o,n,m,l,k,j,i=u.n,h=A.h([],i)
for(t=a.x1,s=b;s<t.length;++s){r=t[s]
q=r.e
p=q==null
o=p?r.d-1:q
n=r.c+1
if(o>n)B.a.i(h,new A.v(n,o))
if(r.Q&&!p)B.a.i(h,new A.v(q,r.d-1))}B.a.ac(h,new A.kn())
m=A.h([],i)
for(i=h.length,l=0;l<h.length;h.length===i||(0,A.w)(h),++l){k=h[l]
if(m.length!==0&&k.a<=B.a.gK(m).b){if(0>=m.length)return A.a(m,-1)
j=m.pop()
t=j.b
p=k.b
t=t>p?t:p
B.a.i(m,new A.v(j.a,t))}else B.a.i(m,k)}return m},
rr(a){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f=a.a,e=f.e
e===$&&A.f()
t=A.h([new A.az(0,e,16)],u.mO)
s=0
for(;;){e=f.Q
e===$&&A.f()
if(!(s<e.length))break
r=A.d8(a,s)
if(!(s<e.length))return A.a(e,s)
e=e[s]
if(!(s<6))return A.a(B.cu,s)
B.a.i(t,new A.az(r,e,B.cu[s]));++s}for(f=t.length,e=a.k3,q=0;q<t.length;t.length===f||(0,A.w)(t),++q){r=t[q]
p=r.a
o=r.b
n=A.d7(a,r.c,2,o,!1)
if(n==null)continue
for(r=n.a,m=n.b.a,l=m.length,k=l-1,s=0;s<r.length-1;++s){j=r[s]
i=p+j
if(j>=o)throw A.b(B.fm)
j=s*2
h=j>k
if(h)A.d(B.b)
if(!(j<l))return A.a(m,j)
g=m[j]&31
if(B.pH.q(0,g)){h=a.R
h===$&&A.f()
if(!(i>=0&&i<h.length))return A.a(h,i)
h=h[i]!==g}else h=!0
if(h)throw A.b(B.e1);++j
h=j>k
if(h)A.d(B.b)
if(!(j<l))return A.a(m,j)
e.j(0,i,m[j])}}},
rp(a3,a4,a5,a6){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a=null,a0=A.h([],u.n3),a1=a3.x1,a2=a1.length
for(t=a3.k3,s=a3.d,r=a3.k2,q=a4;q<a5;++q){p=a3.R
p===$&&A.f()
if(!(q>=0&&q<p.length))return A.a(p,q)
switch(p[q]){case 19:p=a0.length
if(p>=64||a2>=2e4)throw A.b(B.eO)
o=a2+1
B.a.i(a0,new A.h6(a2,q,p===0?a:B.a.gK(a0).a))
a2=o
break
case 20:if(a0.length===0||B.a.gK(a0).d!=null)throw A.b(B.fn)
B.a.gK(a0).d=q
break
case 21:n=a0.length
if(n===0)throw A.b(B.dv)
if(0>=n)return A.a(a0,-1)
m=a0.pop()
l=m.d
n=l==null
k=n?q:l
j=m.b
i=q-j-1
if(k-j>1048576||i>16777216-a3.dx)throw A.b(B.e8)
a3.dx+=i
h=t.h(0,q)
if(h==null)h=0
if(t.v(q))g=(h&128)!==0!==!n||(h&64)!==0!==(m.c!=null)
else g=!1
if(g)s.i(0,B.nA)
f=(h&32)!==0
if(f&&!n)r.i(0,l)
g=j+1
e=p.BYTES_PER_ELEMENT
d=(A.bO(g,k,B.c.V(p.byteLength,e))-g)*e
if(B.c.L(d,2)!==0)A.d(A.au("The number of bytes to view must be a multiple of 2",a))
c=A.ai(J.pI(B.ac.gan(p),p.byteOffset+g*e,B.c.D(d,2)),0,a)
p=A.ch("^\\s*([A-Za-z][A-Za-z0-9_]*|=)",!0).cE(c)
if(p==null)b=a
else{p=p.b
if(1>=p.length)return A.a(p,1)
p=p[1]
p=p==null?a:p.toUpperCase()
b=p}if(b==null)b=""
p=n?"":A.ro(a3,l+1,q)
B.a.i(a1,new A.c6(m.a,a6,j,q+1,l,m.c,c,p,b,(h&16)!==0,(h&12)!==0,f,!1,!1,!1,B.d0,a))
break}}if(a0.length!==0)throw A.b(B.hz)},
ro(a,b,c){var t,s,r,q,p=A.h([],u.u),o=new A.a_("")
for(t=a.k2,s=b;s<c;++s){r=a.R
r===$&&A.f()
if(!(s>=0&&s<r.length))return A.a(r,s)
q=r[s]
if(q===19){B.a.i(p,!1)
continue}if(q===20){r=p.length
if(r===0)throw A.b(B.as)
B.a.j(p,r-1,!t.q(0,s))
continue}if(q===21){r=p.length
if(r===0)throw A.b(B.as)
if(0>=r)return A.a(p,-1)
p.pop()
continue}if(B.a.q(p,!1))continue
if(q===13||q===11)o.a+="\n"
else if(q===7)o.a+="\t"
else if(q===30){r=A.L(8209)
o.a+=r}else if(q===31){r=A.L(173)
o.a+=r}else if(q>=32||q===9||q===10||q===12||q===14){r=A.L(q)
o.a+=r}}if(p.length!==0)throw A.b(B.as)
t=o.a
return t.charCodeAt(0)==0?t:t},
ol(b9,c0){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6=b9.a,b7=b6.a6(c0?13:12),b8=b7.b
if(b8===0){b9.d.i(0,B.i)
b6=b6.b
b6===$&&A.f()
return new A.h7(B.oe,new A.eH(0,b6.a.length,0,B.n),null)}if(b8<12||B.c.L(b8-4,8)!==0)throw A.b(B.f5)
t=B.c.D(b8-4,8)
if(t>8192)throw A.b(B.u)
s=b6.c
s===$&&A.f()
s=s.N(0,b7.a,b8)
r=A.y(s)
q=(t+1)*4
p=A.h([],u.e6)
for(s=s.length-4,o=-1,n=null,m=0;m<t;o=h){l=m*4
k=l>s
if(k)A.d(B.b)
j=r.getUint32(l,!0);++m
k=m*4
i=k>s
if(i)A.d(B.b)
h=r.getUint32(k,!0)
if(h<=j||j<o)throw A.b(B.dC)
l=q+l
if(l>=0)k=l>s
else k=!0
if(k)A.d(B.b)
l=r.getUint32(l,!0)
k=b6.b
k===$&&A.f()
l=(l&4194303)*512
i=l>k.a.length-512
if(i)A.d(B.b)
l=A.B(k.a,l,l+512)
k=A.y(l)
i=511>l.length-1
if(i)A.d(B.b)
i=l.length
if(511>=i)return A.a(l,511)
g=l[511]
f=(g+1)*4
e=f+g*(c0?13:1)
if(g===0||e>511)throw A.b(B.eD)
d=g*4
c=d>i-4
if(c)A.d(B.b)
n=k.getUint32(d,!0)
for(d=i-4,c=i-1,b=i-2,a=j,a0=-1,a1=0;a1<g;a1=a5,a0=a6){a2=a1*4
a3=a2>d
if(a3)A.d(B.b)
a4=k.getUint32(a2,!0)
a5=a1+1
a2=a5*4
a3=a2>d
if(a3)A.d(B.b)
a6=k.getUint32(a2,!0)
if(a6<=a4||a4<a0)throw A.b(B.dD)
if(a6<=j||a4>=h)continue
a7=a4<j?j:a4
a8=a6>h?h:a6
if(a7!==a)throw A.b(B.br)
a2=f+a1*(c0?13:1)
a3=a2>c
if(a3)A.d(B.b)
if(!(a2<i))return A.a(l,a2)
a9=l[a2]*2
b0=0
if(a9!==0){if(a9<e||a9>=511)throw A.b(B.fM)
a2=a9>c
if(a2)A.d(B.b)
if(!(a9<i))return A.a(l,a9)
b1=l[a9]
b2=a9+1
b3=b2+b1
if(c0){if(b1===0){b4=a9+2
a2=b2>c
if(a2)A.d(B.b)
if(!(b2<i))return A.a(l,b2)
b3=b4+2*l[b2]
b2=b4}else b3=a9+2*b1
if(b3-b2<2)throw A.b(B.hx)
a2=b2>b
if(a2)A.d(B.b)
b0=k.getUint16(b2,!0)
b2+=2}if(b3>511||b3<b2)throw A.b(B.fE)
a2=b3-b2
if(a2<0||b2>i-a2)A.d(B.b)
a2=A.B(l,b2,b2+a2)
b5=b9.co(a2,0,c0&&b1===0)}else b5=B.n
B.a.i(p,new A.eH(a7,a8,b0,b5))
if(p.length>2e5)throw A.b(B.h1)
a=a8}if(a!==h)throw A.b(B.br)}return new A.h7(p,null,n)},
ru(a3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0=a3.a,a1=a0.a6(15),a2=a1.b
if(a2===0)return
a0=a0.c
a0===$&&A.f()
a0=a0.N(0,a1.a,a2)
t=A.y(a0)
s=new A.M(a0,t)
r=s.n(0)===65535?2:0
q=s.n(r)
p=s.n(r+2)
r+=4
if(q>4096||p>1024)throw A.b(B.eE)
for(o=a0.length,n=a3.as,m=a3.at,l=o-2,k=u.t,j=o-1,i=0;i<q;++i){h=r>=0
if(h)g=r>j
else g=!0
if(g)A.d(B.b)
if(!(r>=0&&r<o))return A.a(a0,r)
f=a0[r]+1
if(f<42||(f&1)===1)throw A.b(B.iW)
g=f+p
if(h)h=r>o-g
else h=!0
if(h)A.d(B.b)
e=A.h([],k)
c=r+40
h=r+f
for(;;){if(!(c<h)){d=!1
break}b=c>l
if(b)A.d(B.b)
a=t.getUint16(c,!0)
if(a===0){d=!0
break}B.a.i(e,a)
c+=2}if(!d)throw A.b(B.iK)
A.dc(e)
B.a.i(n,A.ai(e,0,null))
h=r+4
b=h>j
if(b)A.d(B.b)
if(!(h<o))return A.a(a0,h)
B.a.i(m,new A.eg())
r+=g}if(r!==o)throw A.b(B.dZ)},
rw(c4){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8,b9,c0=null,c1=c4.a,c2=c1.a6(1),c3=c2.b
if(c3===0)return
c1=c1.c
c1===$&&A.f()
c1=c1.N(0,c2.a,c3)
t=A.y(c1)
s=new A.M(c1,t)
r=s.n(0)
s.m(2,r)
if(r<4)throw A.b(B.eV)
q=s.n(2)
p=s.n(4)
if(q>4096||p<10||p>64||(p&1)===1)throw A.b(B.hv)
if(r>=18){c4.ay=s.F(14)
c4.ch=s.F(16)
c4.CW=s.F(18)}if(r>=20)c4.cx=s.F(20)
o=2+r
for(n=c4.y,m=c4.d,l=c4.c,k=p+4,j=p+2,i=u.t,h=c1.length,g=h-2,f=0;f<q;++f){if(o>=0)e=o>g
else e=!0
if(e)A.d(B.b)
d=t.getUint16(o,!0)
o+=2
if(d===0)continue
if(o>=0)e=o>h-d
else e=!0
if(e)A.d(B.b)
c=o+d
e=A.B(c1,o,c)
b=A.y(e)
a=0>e.length-p
if(a)A.d(B.b)
a=0>e.length-2
if(a)A.d(B.b)
a=b.getUint16(0,!0)
a0=2>e.length-2
if(a0)A.d(B.b)
a1=b.getUint16(2,!0)
a2=a1&15
a0=4>e.length-2
if(a0)A.d(B.b)
a3=b.getUint16(4,!0)&15
a0=p>e.length-2
if(a0)A.d(B.b)
a4=b.getUint16(p,!0)
if(a4>1024)throw A.b(B.fu)
a0=j>e.length-(a4+1)*2
if(a0)A.d(B.b)
a0=A.h([],i)
for(a5=e.length,a6=a5-2,a7=0;a7<a4;++a7){a8=j+a7*2
a9=a8>a6
if(a9)A.d(B.b)
a0.push(b.getUint16(a8,!0))}A.dc(a0)
a8=a4*2
a9=j+a8
b0=a9>a6
if(b0)A.d(B.b)
if(b.getUint16(a9,!0)!==0)throw A.b(B.fw)
b1=k+a8
for(a8=a2===1,a9=a2===3,b0=a2===2,b2=B.n,b3=B.n,b4=B.n,b5=0;b5<a3;++b5){if(b1>=0)b6=b1>a6
else b6=!0
if(b6)A.d(B.b)
b7=b.getUint16(b1,!0)
b1+=2
if(b1>=0)b6=b1>a5-b7
else b6=!0
if(b6)A.d(B.b)
b8=b1+b7
b9=A.B(e,b1,b8)
if(a9&&b5===0)b4=A.f6(b9,l,c0,!1)
else{if(!(a8&&b5===0))b6=a9&&b5===1
else b6=!0
if(b6){if(b7<2)throw A.b(B.el)
b2=a9?A.f6(A.B(b9,2,c0),l,c0,!1):c4.b6(A.B(b9,2,c0))}else{b6=!0
if(!(a8&&b5===1))if(!(b0&&b5===0))b6=a9&&b5===2
if(b6)b3=a9?A.f6(b9,l,c0,!1):c4.b6(b9)
else if(b7!==0)m.i(0,B.i)}}b1=(b8&1)===1?b8+1:b8
if(b1<0||0>a5-b1)A.d(B.b)}if(!a8&&!b0&&!a9)m.i(0,B.i)
n.j(0,f,new A.d3(A.ai(a0,0,c0),a&4095,a1>>>4,a2,b2,b3,b4))
o=c}if(o<h)m.i(0,B.i)},
d6(a,b,c){var t,s,r,q,p,o,n,m,l=a.z,k=l.h(0,b)
if(k!=null)return k
if(b===4095)return B.ah
if(c>64||!a.Q.i(0,b))throw A.b(B.fY)
t=a.y
s=t.h(0,b)
if(s==null){a.Q.Z(0,b)
if(b===0||b===10)return B.ah
a.d.i(0,B.aL)
r=t.h(0,0)==null?B.ah:A.d6(a,0,c+1)
l.j(0,b,r)
return r}t=s.c
q=t===4095?B.ah:A.d6(a,t,c+1)
t=u.N
p=u.X
o=A.aN(q.a,t,p)
n=q.b
p=A.aN(n,t,p)
t=s.b
if(t>=1&&t<=9)o.j(0,"outline",t-1)
t=a.c
m=a.d
A.d9(s.e,o,t,m,!0,null)
A.f4(s.f,p,n,t,m,null,!0,null)
a.Q.Z(0,b)
p=new A.bz(o,p)
l.j(0,b,p)
return p},
ok(a,b,c){var t=a.y.h(0,b)
if((t==null?null:t.d)!==1)return B.q
return(c==null?A.d6(a,b,0):A.mE(a,b,c)).a},
rx(a){return new A.kp(a)},
rs(a){var t=a.y,s=A.u(t).k("a9<1,2>"),r=s.k("a3<l.E>"),q=A.a6(new A.a3(new A.a9(t,s),s.k("o(l.E)").a(new A.ko()),r),r.k("l.E"))
t=q.length
if(t===0)return null
if(t!==1||B.a.gbX(q).b.d!==2)throw A.b(B.dH)
return a.bh(A.d6(a,B.a.gbX(q).a,0).b)},
rt(a1){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b=a1.a,a=b.a6(51),a0=a.b
if(a0===0)return
b=b.c
b===$&&A.f()
b=b.N(0,a.a,a0)
t=A.y(b)
s=new A.M(b,t)
r=s.n(0)===65535
q=r?2:0
p=s.n(q)
o=s.n(q+2)
q+=4
if(p>32768||o>1024)throw A.b(B.fx)
for(n=a1.ax,m=b.length,l=m-1,k=m-2,j=u.t,i=0;i<p;++i){if(r){if(q>=0)h=q>k
else h=!0
if(h)A.d(B.b)
g=t.getUint16(q,!0)}else{if(q>=0)h=q>l
else h=!0
if(h)A.d(B.b)
if(!(q>=0&&q<m))return A.a(b,q)
g=b[q]}q+=r?2:1
if(g>4096)throw A.b(B.eh)
h=r?2:1
if(q>=0)h=q>m-(g*h+o)
else h=!0
if(h)A.d(B.b)
h=A.h([],j)
for(f=0;f<g;++f){if(r){e=q+f*2
if(e>=0)d=e>k
else d=!0
if(d)A.d(B.b)
e=t.getUint16(e,!0)}else{e=q+f
d=e>=0
if(d)c=e>l
else c=!0
if(c)A.d(B.b)
if(!(e>=0&&e<m))return A.a(b,e)
c=B.ab.h(0,b[e])
if(c==null){if(d)d=e>l
else d=!0
if(d)A.d(B.b)
e=b[e]}else e=c}h.push(e)}A.dc(h)
B.a.i(n,A.ai(h,0,null))
q+=g*(r?2:1)+o}if(q!==m)throw A.b(B.fO)},
rv(a9){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7=a9.a,a8=a7.e
a8===$&&A.f()
if(a8===0)return B.cz
t=A.qV(a9)
s=a7.a6(6)
r=s.b
if(r===0)return A.h([A.mB(a9,t,0,a8,!0)],u.iK)
if(r<20||B.c.L(r-4,16)!==0)throw A.b(B.fp)
q=B.c.D(r-4,16)
if(q>4096)throw A.b(B.k_)
p=a7.c
p===$&&A.f()
p=p.N(0,s.a,r)
o=A.y(p)
if(new A.M(p,o).p(0)!==0)throw A.b(B.iw)
n=(q+1)*4
m=A.h([],u.iK)
for(l=a9.c,k=a9.d,j=u.B,p=p.length-4,i=q>1,h=q-1,g=0;g<q;g=c){f=g*4
e=f>p
if(e)A.d(B.b)
d=o.getUint32(f,!0)
c=g+1
f=c*4
e=f>p
if(e)A.d(B.b)
b=o.getUint32(f,!0)
a=g===0&&i&&d===0&&b===0
f=!0
if(!(b<=d&&!a))if(d<a8)f=g<h&&b>a8
if(f)throw A.b(B.hd)
if(b>a8)a0=a8
else a0=b
f=!a
e=!1
if(f)if(g<h){e=a9.R
e===$&&A.f()
a1=a0-1
if(!(a1>=0&&a1<e.length))return A.a(e,a1)
a1=e[a1]!==12
e=a1}if(e)throw A.b(B.eq)
e=n+g*12+2
if(e>=0)a1=e>p
else a1=!0
if(a1)A.d(B.b)
a2=o.getUint32(e,!0)
if(a2!==4294967295){e=a7.b
e===$&&A.f()
a1=a2>e.a.length-2
if(a1)A.d(B.b)
a3=e.b.getUint16(a2,!0)
e=a7.b
a1=a2+2
a4=a1>e.a.length-a3
if(a4)A.d(B.b)
a5=a9.b6(A.B(e.a,a1,a1+a3))}else a5=B.n
e=A.a6(a5,j)
if(f)B.a.C(e,a9.ck(a7.b2(a0-1)))
a6=A.tZ(e,l,k,t)
if(a)k.i(0,B.nu)
B.a.i(m,A.mB(a9,a6,d,a0,!0))}if(B.a.gK(m).e!==a8)throw A.b(B.h5)
return m},
t9(a){var t
if(a==null)return null
t=a.b
if(t<91){if(!(t<91))return A.a(B.cr,t)
return B.cr[t]}return a.a},
t1(a,b){var t,s=a.a
switch(s){case 33816:b.j(0,"frameX",a.b.F(0))
return!0
case 33817:b.j(0,"frameY",a.b.F(0))
return!0
case 33818:b.j(0,"frameWidth",a.b.n(0))
return!0
case 9755:s=a.b
s.m(0,1)
s=s.a
if(0>=s.length)return A.a(s,0)
b.j(0,"frameAnchor",s[0])
return!0
case 9251:s=a.b
s.m(0,1)
s=s.a
if(0>=s.length)return A.a(s,0)
b.j(0,"frameWrap",s[0])
return!0}t=B.cL.h(0,s)
if(t==null)return!1
b.j(0,t,A.cm(a.b))
return!0},
tN(a){var t=A.t(a.h(0,"frameX")),s=A.t(a.h(0,"frameY")),r=A.t(a.h(0,"frameWidth")),q=A.t(a.h(0,"frameAnchor")),p=A.t(a.h(0,"frameWrap")),o=!1
if((t==null?0:t)===0)if((s==null?0:s)===0)if((r==null?0:r)===0)if(q==null||B.c.T(q,4)===15)o=(p==null?0:p)===0
if(o)return null
return new A.eT([q,r,p,t,s])},
t2(a,b,c){var t,s,r,q,p,o="pageNumberStart",n="pageNumberFormat",m=a.b,l=new A.lo(),k=a.a
switch(k){case 12293:b.j(0,"equalColumnWidths",A.cm(m))
break
case 61955:case 61956:m.m(0,1)
t=m.a
if(0>=t.length)return A.a(t,0)
s=l.$3(t[0],0,43)
r=k===61955
k=m.n(1)
q=l.$3(k,r?718:0,31680)
p=r?"columnWidths":"columnSpaces"
k=u.S
k=A.m(k,k)
t=u.F.a(b.h(0,p))
if(t!=null)k.C(0,t)
k.j(0,s,q)
b.j(0,p,k)
break
case 12313:b.j(0,"columnSeparator",A.cm(m))
break
case 12840:b.j(0,"sectionRightToLeft",A.cm(m))
break
case 12842:b.j(0,"sectionRightToLeftGutter",A.cm(m))
break
case 12314:m.m(0,1)
k=m.a
if(0>=k.length)return A.a(k,0)
b.j(0,"pageVerticalAlignment",l.$3(k[0],0,3))
break
case 12307:m.m(0,1)
k=m.a
if(0>=k.length)return A.a(k,0)
b.j(0,"lineNumberRestart",l.$3(k[0],0,2))
break
case 20501:b.j(0,"lineNumberInterval",l.$3(m.n(0),0,100))
break
case 20507:b.j(0,"lineNumberStart",m.n(0)+1)
break
case 36886:b.j(0,"lineNumberDistance",l.$3(m.n(0),0,31680))
break
case 12305:b.j(0,"restartPageNumbering",A.cm(m))
break
case 12306:b.j(0,"suppressEndnotes",!A.cm(m))
break
case 12347:m.m(0,1)
k=m.a
if(0>=k.length)return A.a(k,0)
b.j(0,"footnotePosition",l.$3(k[0],1,2))
break
case 12348:m.m(0,1)
k=m.a
if(0>=k.length)return A.a(k,0)
b.j(0,"footnoteRestart",l.$3(k[0],0,2))
break
case 12350:m.m(0,1)
k=m.a
if(0>=k.length)return A.a(k,0)
b.j(0,"endnoteRestart",l.$3(k[0],0,1))
break
case 20543:case 20545:k=k===20543?"footnoteContinuousOffset":"endnoteContinuousOffset"
b.j(0,k,l.$3(m.n(0),0,16383))
break
case 20544:case 20546:k=k===20544?"footnote":"endnote"
A.mF(b,k,m.n(0),c)
break
case 20508:b.j(0,o,m.n(0))
break
case 28740:b.j(0,o,l.$3(m.p(0),0,2147483646))
break
case 12302:m.m(0,1)
k=m.a
if(0>=k.length)return A.a(k,0)
s=k[0]
if(s<5)b.j(0,n,B.nH[s])
else{b.Z(0,n)
b.j(0,"_unsupportedSection",!0)
c.i(0,B.i)}break
case 20530:b.j(0,"documentGrid",l.$3(m.n(0),0,3))
break
case 36913:b.j(0,"gridLinePitch",l.$3(m.F(0),1,31680))
break
case 28720:b.j(0,"gridCharacterSpace",l.$3(m.B(0),-670925,6488064))
break
default:return!1}return!0},
tY(a){var t,s,r,q,p,o,n,m="gridLinePitch",l=A.t(a.h(0,"columns"))
if(l==null)l=1
t=A.b5(a.h(0,"equalColumnWidths"))
t=t===!1
s=!t
r=u.F
q=r.a(a.h(0,"columnWidths"))
if(q==null)q=B.aS
p=r.a(a.h(0,"columnSpaces"))
if(p==null)p=B.aS
r=!1
if(t){if(l>1)if(q.gl(q)===l){o=J.nt(l,u.S)
for(n=0;n<l;++n)o[n]=n
t=B.a.J(o,new A.lG(q))}else t=!0
else t=r
s=!1}else t=r
if(t)throw A.b(B.h8)
t=!s
if(t)r=q.gaj().J(0,new A.lH(l))||p.gaj().J(0,new A.lI(l))
else r=!1
if(r)throw A.b(B.dY)
r=A.t(a.h(0,"documentGrid"))
if(r==null)r=0
if(!(r>=0&&r<4))return A.a(B.cx,r)
if(B.cx[r]!==B.bB&&a.h(0,m)==null)throw A.b(B.h2)
if(t&&q.gai(q)){t=[]
for(n=0;n<l;++n){q.h(0,n).toString
p.h(0,n)
t.push(new A.ei())}}else t=B.od
A.D(t,u.hw)
J.k(a.h(0,"columnSeparator"),!0)
J.k(a.h(0,"sectionRightToLeft"),!0)
J.k(a.h(0,"sectionRightToLeftGutter"),!0)
t=A.t(a.h(0,"pageVerticalAlignment"))
if(t==null)t=0
if(!(t>=0&&t<4))return A.a(B.oz,t)
A.t(a.h(0,"lineNumberInterval"))
A.t(a.h(0,"lineNumberStart"))
A.t(a.h(0,"lineNumberDistance"))
t=A.t(a.h(0,"lineNumberRestart"))
if(t==null)t=0
if(!(t>=0&&t<3))return A.a(B.ow,t)
J.k(a.h(0,"restartPageNumbering"),!0)
A.t(a.h(0,"pageNumberStart"))
A.da(a.h(0,"pageNumberFormat"))
A.t(a.h(0,m))
A.t(a.h(0,"gridCharacterSpace"))
A.oP(a,"footnote")
A.oP(a,"endnote")
t=A.t(a.h(0,"footnotePosition"))
switch(t==null?1:t){case 0:break
case 1:break
default:break}switch(a.h(0,"endnotePosition")){case 0:break
case 3:break
default:break}J.k(a.h(0,"suppressEndnotes"),!0)
return new A.iF()},
mF(a,b,c,d){var t,s,r=c===23||c===40
if(c===255)t="none"
else if(r)t="decimal"
else{s=c<60?B.cq[c]:null
t=s}a.j(0,b+"FormatCode",c)
a.j(0,b+"Format",t)
a.j(0,b+"FormatFallback",r)
if(t==null||r){a.j(0,"_unsupportedSection",!0)
d.i(0,B.i)
d.i(0,B.nB)}},
oP(a,b){var t,s,r=A.t(a.h(0,b+"Restart"))
if(r==null)r=0
if(!(r>=0&&r<3))return A.a(B.cy,r)
t=B.cy[r]
s=A.t(a.h(0,b+"ContinuousOffset"))
r=b+"Format"
if(a.v(r))A.da(a.h(0,r))
if(!(t===B.bE&&s!=null))A.t(a.h(0,b+"Start"))
A.t(a.h(0,b+"FormatCode"))
J.k(a.h(0,b+"FormatFallback"),!0)
return new A.ig()},
qV(a){var t,s,r,q,p,o,n,m,l,k,j=a.a,i=j.a6(31),h=i.b
if(h===0)return A.m(u.N,u.X)
t=j.c
t===$&&A.f()
t=t.N(0,i.a,h)
s=new A.M(t,A.y(t))
r=s.n(54)&3
if(r!==0&&r!==3)throw A.b(B.jQ)
q=u.N
p=u.X
o=A.dC(["endnotePosition",r],q,p)
n=j.y.w
if(n==null){j=j.d
j===$&&A.f()
n=j}if(n>217)return o
s.m(0,1)
if(0>=t.length)return A.a(t,0)
m=t[0]>>>5&3
l=s.n(2)
k=s.n(52)
if(m===3||(l&3)===3||(k&3)===3)throw A.b(B.hj)
o.C(0,A.dC(["footnotePosition",m,"footnoteRestart",l&3,"footnoteStart",l>>>2,"endnoteRestart",k&3,"endnoteStart",k>>>2],q,p))
if(h>=500){j=a.d
A.mF(o,"footnote",s.n(492),j)
A.mF(o,"endnote",s.n(494),j)}return o},
rz(a){var t
try{A.ry(a)}catch(t){if(A.a4(t) instanceof A.c){B.a.W(a.xr)
a.y1.W(0)
a.y2.W(0)
a.d.i(0,B.aJ)}else throw t}},
ry(d8){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8,b9,c0,c1,c2,c3,c4,c5,c6,c7,c8,c9,d0,d1,d2=d8.a,d3=d2.a6(73),d4=d3.a,d5=d3.b,d6=d2.a6(74),d7=d6.b
if(d5===0&&d7===0)return
if(d5<2||d7<4)throw A.b(B.ka)
t=d2.c
t===$&&A.f()
s=t.F(d4)
if(s<0||s>4096||d5!==2+s*28)throw A.b(B.eC)
r=u.S
q=A.m(r,u.p6)
p=d4+d5
for(o=t.b,n=t.a,m=n.length,l=m-2,k=u.aj,j=d4+2,i=m-4,h=m-1,g=0,f=0;f<s;++f){e=j+f*28
d=e>i
if(d)A.d(B.b)
c=o.getInt32(e,!0)
if(c===-1||q.v(c))throw A.b(B.fR)
d=e+26
b=d>h
if(b)A.d(B.b)
if(!(d<m))return A.a(n,d)
a=(n[d]&1)!==0?1:9
g+=a
if(g>2e4)throw A.b(B.iV)
a0=A.h([],k)
for(d=e+8,a1=0;a1<a;++a1,p=a5){b=d+a1*2
a2=b>l
if(a2)A.d(B.b)
a3=o.getUint16(b,!0)
a4=A.on(d8,t,p,a1,a3===4095?null:a3)
a5=a4.b
B.a.i(a0,a4.a)}q.j(0,c,a0)}t=t.N(0,d6.a,d7)
o=A.y(t)
a6=new A.M(t,o)
a7=a6.p(0)
if(a7>2046)throw A.b(B.hP)
n=a7*16
a6.m(4,n)
a8=4+n
a9=A.m(r,r)
b0=A.z(r)
for(n=t.length,m=n-4,l=n-1,b1=0;b1<a7;++b1){b2=4+b1*16
k=b2>m
if(k)A.d(B.b)
b3=o.getInt32(b2,!0)
a9.am(b3,new A.kq(b1))
k=b2+12
j=k>l
if(j)A.d(B.b)
if(!(k<n))return A.a(t,k)
if(t[k]!==0)b0.i(0,b3)}for(k=d8.y2,j=u.cp,i=d8.xr,h=d8.y1,d=u.ih,b1=0;b1<a7;b1=c){b2=4+b1*16
b=b2>m
if(b)A.d(B.b)
b3=o.getInt32(b2,!0)
b4=q.h(0,b3)
b=b2+12
a2=b>l
if(a2)A.d(B.b)
if(!(b<n))return A.a(t,b)
b5=t[b]
if(b4==null||b5>9)throw A.b(B.fb)
if(a8>=0)b=a8>m
else b=!0
if(b)A.d(B.b)
b6=o.getUint32(a8,!0)
if(b6!==4294967295){b=d2.e
b===$&&A.f()
b=b6>b}else b=!1
if(b)throw A.b(B.hp)
a8+=4
b=A.a6(b4,d)
b7=A.m(r,r)
b8=A.z(r)
for(b9=0;b9<b5;++b9){if(a8>=0)a2=a8>m
else a2=!0
if(a2)A.d(B.b)
c0=o.getInt32(a8,!0)
a2=a8+4
if(a2>=0)c1=a2>m
else c1=!0
if(c1)A.d(B.b)
c2=o.getUint32(a2,!0)
a8+=8
a1=c2&15
c3=(c2&16)!==0
if(a1>=b.length||!b8.i(0,a1))throw A.b(B.eZ)
if((c2&32)!==0){if(!(a1<b.length))return A.a(b,a1)
c4=A.on(d8,a6,a8,a1,b[a1].c)
c5=c4.a
a5=c4.b
B.a.j(b,a1,c5)
if(c3)b7.j(0,a1,c5.a.e)
a8=a5}else if(c3){if(c0<0||c0>32767)throw A.b(B.j3)
b7.j(0,a1,c0)
if(!(a1<b.length))return A.a(b,a1)
c6=b[a1]
c7=c6.a
B.a.j(b,a1,new A.bU(new A.bF(c7.a,c7.b,c7.c,c7.d,c0,c7.f,c7.r,c7.w,c7.x,c7.y,c7.z,c7.Q,!0),c6.b,c6.c))}}c=b1+1
a2=A.V(b7,r,r)
c1=!b0.q(0,b3)&&a9.h(0,b3)!==c?a9.h(0,b3):null
c8=A.N(b)
c9=A.ae(new A.X(b,c8.k("@(1)").a(new A.kr()),c8.k("X<1,@>")),!1,j)
c9.$flags=3
d0=new A.aY(c,b3,c1,a2,c9)
B.a.i(i,d0)
h.j(0,c,d0)
for(a2=b.length,d1=0;d1<b.length;b.length===a2||(0,A.w)(b),++d1){a1=b[d1]
k.j(0,new A.v(c,a1.a.a),a1)}}if(a8!==n)throw A.b(B.jK)
if(A.nF(i).d.a!==0)d8.d.i(0,B.aJ)},
on(b9,c0,c1,c2,c3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8=null
c0.m(c1,28)
t=c0.B(c1)
s=c1+4
c0.m(s,1)
r=c0.a
q=r.length
if(!(s<q))return A.a(r,s)
p=r[s]
s=c1+5
c0.m(s,1)
if(!(s<q))return A.a(r,s)
o=r[s]
s=c1+15
c0.m(s,1)
if(!(s<q))return A.a(r,s)
n=r[s]
s=c1+26
c0.m(s,1)
if(!(s<q))return A.a(r,s)
m=r[s]
s=p===23
l=!s&&p!==255
k=l&&(o&8)!==0
if(p===255)j="none"
else j=p<60?B.cq[p]:b8
i=!0
if(j!=null)if(!B.p9.q(0,p)){if(l)h=t<0||t>32767
else h=!1
if(!h)if((o&3)!==3)if(n<=2)i=k&&m>c2}if(i)throw A.b(B.eQ)
i=c1+25
c0.m(i,1)
if(!(i<q))return A.a(r,i)
g=r[i]
i=c1+24
c0.m(i,1)
if(!(i<q))return A.a(r,i)
f=r[i]
i=c1+28
e=b9.b6(c0.N(0,i,g))
i+=g
d=b9.b6(c0.N(0,i,f))
c=i+f
b=c0.n(c)
c+=2
if(b>1024)throw A.b(B.jR)
a=A.l3(b9,c0,c,b)
i=u.S
a0=A.m(i,i)
for(h=a.length,a1=c1+6,a2=q-1,a3=0,a4=0;a4<9;++a4,a3=a7){a5=a1+a4
a6=a5>a2
if(a6)A.d(B.b)
if(!(a5<q))return A.a(r,a5)
a7=r[a5]
if(a7===0)break
if(a4>c2||a7<=a3||a7>b)throw A.b(B.h4)
a5=a7-1
if(!(a5>=0&&a5<h))return A.a(a,a5)
a8=a.charCodeAt(a5)
if(a8>c2)throw A.b(B.kb)
a0.j(0,a5,a8)}if(s)s=b!==1||a0.a!==0
else s=!1
if(s)throw A.b(B.eF)
a9=A.h([],u.t)
for(a4=0,s="";a4<h;++a4){a8=a0.h(0,a4)
if(a8!=null){B.a.i(a9,s.length)
s+="%"+(a8+1)}else{b0=a.charCodeAt(a4)
if(b0<32&&b0!==9)throw A.b(B.et)
s+=A.L(b0)}}r=u.N
q=u.X
b1=A.m(r,q)
b2=A.m(r,q)
h=c3==null
a1=!h
if(a1){a2=b9.y.h(0,c3)
if((a2==null?b8:a2.d)!==1)throw A.b(B.ir)
b3=A.d6(b9,c3,0)
b1.C(0,b3.a)
b2.C(0,b3.b)}a2=b9.c
a5=b9.d
A.d9(e,b1,a2,a5,!0,b8)
A.f4(d,b2,A.aN(b2,r,q),a2,a5,b8,!0,b8)
i=A.D(a9,i)
r=l?t:1
if(!(n<3))return A.a(B.cw,n)
q=B.cw[n]
a2=k?m:b8
a5=o&3
if(a5===1)a5=1
else a5=a5===2?2:0
a5=B.Q[a5]
a6=b9.bI(b1,h?0:c3)
a1=b9.d3(b2,a1)
b4=u.kI
b5=A.z(b4)
for(b6=0;b6<15;++b6){b7=B.nP[b6]
if(b2.v(b7.b))b5.i(0,b7)}return new A.v(new A.bU(new A.bF(c2,j,s.charCodeAt(0)==0?s:s,i,r,q,(o&4)!==0,a2,a5,a6,a1,A.ex(b5,b4),!0),A.D(e,u.B),c3),c+b*2)},
oo(a,b){var t,s=A.t(b.h(0,"listId"))
if(s==null)s=0
if(s===0||s===-2047)return null
if(s===2047)throw A.b(B.jH)
t=A.t(b.h(0,"listLevel"))
if(t==null)t=0
if(t>8&&t!==12)throw A.b(B.j9)
return t},
om(a,b,c){var t,s,r,q,p,o,n,m="listId",l="listLevel",k="leftIndent",j="firstIndent",i=A.t(b.h(0,m))
if(i==null)i=0
t=A.oo(a,b)
if(t==null||t===12){if(i===-2047||t===12)b.j(0,m,0)
b.Z(0,l)
return c}s=a.y2.h(0,new A.v(Math.abs(i),t))
if(s==null){a.d.i(0,B.aJ)
return c}r=b.h(0,k)
q=b.h(0,j)
p=s.c
if(p!=null){o=A.d6(a,p,0)
b.C(0,o.a)
n=A.aN(c,u.N,u.X)
n.C(0,o.b)
c=n}A.d9(s.b,b,a.c,a.d,!0,null)
if(i<0){b.j(0,k,r)
b.j(0,j,q)}b.j(0,m,i)
b.j(0,l,t)
return c},
op(a,b){var t=u.N,s=u.S
return new A.ks(!0,a,A.h([],u.al),A.h([],u.b8),A.h([],u.ce),A.h([],u.cb),A.h([],u.ja),A.h([],u.be),A.h([],u.k7),A.m(t,t),A.m(s,u.mX),A.m(s,u.n1),A.m(s,u.p),A.z(s),A.m(u.w,u.cB),A.h([],u.pc),A.m(s,u.jv),A.jQ(),A.m(s,u.y))},
hm(a,b){var t,s=b.length
if(a.length<s)return!1
for(t=0;t<s;++t)if(a[t]!==b[t])return!1
return!0},
jQ(){var t=u.S
return new A.jP(A.m(t,t),A.m(t,u.p),A.z(t))},
mN(a){var t,s,r,q=u.z
q=A.m(q,q)
for(t=new A.a9(a,A.u(a).k("a9<1,2>")).gE(0);t.t();){s=t.d
r=s.a
if(r!=="_oldCharacter"&&r!=="_oldParagraph"&&r!=="_oldSection")q.j(0,r,s.b)}return A.V(q,u.N,u.X)},
ln(a,b,c){if(a.a.length!==7)throw A.b(B.dL)
b.j(0,c+"RevisionMarked",A.cm(a))
b.j(0,c+"RevisionAuthor",a.F(1))
b.j(0,c+"RevisionDate",a.p(3))},
tj(a){var t,s,r,q,p,o,n=a.a,m=n.length
if(m!==39)throw A.b(B.f1)
a.m(0,1)
if(0>=m)return A.a(n,0)
if(n[0]===0)return null
t=a.n(7)
if(t>15)throw A.b(B.f2)
s=A.h([],u.t)
for(r=a.b,m-=2,q=0;q<t;++q){p=9+q*2
o=p>m
if(o)A.d(B.b)
s.push(r.getUint16(p,!0))}A.dc(s)
return new A.h1(B.f.a0(new Uint8Array(A.a0(n))),A.ai(s,0,null),a.n(1),a.p(3))},
tM(a){var t,s,r,q,p,o,n,m,l,k,j=a.a,i=j.length
if(i!==128)throw A.b(B.bi)
if(A.cm(a)){t=a.n(64)
if(t>31)throw A.b(B.eL)
s=A.h([],u.t)
for(r=a.b,q=i-2,p=0;p<t;++p){o=66+p*2
n=o>q
if(n)A.d(B.b)
s.push(r.getUint16(o,!0))}A.dc(s)
m=A.z(u.S)
for(r=i-1,l=0;l<9;++l){q=8+l
o=q>r
if(o)A.d(B.b)
if(!(q<i))return A.a(j,q)
k=j[q]
if(k===0)continue
q=!0
if(k<=t)if(m.i(0,k)){q=k-1
if(!(q>=0&&q<s.length))return A.a(s,q)
q=s[q]
q=q>=55296&&q<=57343}if(q)throw A.b(B.ef)}}return B.f.a0(new Uint8Array(A.a0(j)))},
tL(a0){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a=null
a0.m(0,1)
t=a0.a
s=t.length
if(0>=s)return A.a(t,0)
if(t[0]===0)return a
r=a0.n(64)
q=A.h([],u.t)
for(p=a0.b,o=s-2,n=0;n<r;++n){m=66+n*2
l=m>o
if(l)A.d(B.b)
q.push(p.getUint16(m,!0))}o=u.S
o=A.m(o,o)
for(m=s-1,k=0;k<9;++k){l=8+k
j=l>m
if(j)A.d(B.b)
if(!(l<s))return A.a(t,l)
j=t[l]
if(j!==0){l=l>m
if(l)A.d(B.b)
o.j(0,j-1,k)}}if(o.a===0||!o.v(0))return a
l=o.$ti.k("I<1>")
i=A.a6(new A.I(o,l),l.k("l.E"))
B.a.bz(i)
for(l=s-4,n=0,j="";n<i.length;){h=i[n]
g=o.h(0,h)
g.toString
f=17+g
e=f>m
if(e)A.d(B.b)
if(!(f<s))return A.a(t,f)
d=t[f]
if(d===40||d>=60)return a;++n
c=n<i.length?i[n]:q.length
b=B.a.aT(q,h+1,c)
if(B.a.J(b,new A.lB()))return a
f=28+g*4
e=f>l
if(e)A.d(B.b)
j=j+("%"+(g+1)+":"+p.getUint32(f,!0)+":"+d+":")+A.ai(b,0,a)}return j.charCodeAt(0)==0?j:j},
rF(a,b){var t,s,r=a.fr
r.W(0)
B.a.W(a.fx)
a.fy.W(0)
a.go.W(0)
a.id.W(0)
for(t=a.x1,s=b;s<t.length;++s)r.j(0,t[s].c,s)},
rA(a,b,c,d,e){var t,s,r,q,p,o,n,m,l=c===19
if(l){t=a.fr.h(0,b)
if(t==null||a.fx.length>=64)throw A.b(B.i8)
B.a.i(a.fx,t)}if(e)s=l||c===20||c===21
else s=!1
if(s){switch(c){case 19:s=1
break
case 20:s=2
break
default:s=4
break}t=B.a.gK(a.fx)
r=a.go
q=r.h(0,t)
r.j(0,t,(q==null?0:q)|s)}if(!l&&c!==20&&c!==21)A.oq(a,b,e)
p=u.oP.a(d.h(0,"displayFieldRevision"))
if(p!=null){l=a.fx
if(l.length!==0){s=a.x1
r=B.a.gK(l)
if(!(r<s.length))return A.a(s,r)
r=s[r].x!=="LISTNUM"
s=r}else s=!0
if(s)throw A.b(B.i_)
t=B.a.gK(l)
o=B.a.J(l,new A.kG(a))
l=a.fy
n=l.h(0,t)
if(n==null)l.j(0,t,new A.h0(p,e||o))
else{m=n.a
if(m!==p)l=m.b!==p.b||m.c!==p.c||m.d!==p.d
else l=!1
if(l)throw A.b(B.jU)
l=n.b
n.b=B.bt.by(l,e||o)}}if(c===21){l=a.fx
s=l.length
if(s===0)throw A.b(B.eu)
if(0>=s)return A.a(l,-1)
l.pop()}},
oq(a,b,c){var t,s,r,q,p
if(!c||a.fx.length===0)return
t=B.a.gK(a.fx)
s=a.x1
if(!(t<s.length))return A.a(s,t)
r=s[t]
s=r.e
if(b>=(s==null?r.d-1:s))return
q=b-r.c-1
p=a.id.am(t,new A.kF())
s=J.am(p)
if(s.gai(p)&&s.gK(p).b===q)s.j(p,s.gl(p)-1,new A.v(s.gK(p).a,q+1))
else{if(++a.k1>2e5)throw A.b(B.b3)
s.i(p,new A.v(q,q+1))}},
rB(a2){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1
if(a2.fx.length!==0)throw A.b(B.fA)
for(t=a2.fy,s=A.bI(new A.I(t,A.u(t).k("I<1>")),u.S),r=a2.go,s.C(0,new A.I(r,A.u(r).k("I<1>"))),q=a2.id,s.C(0,new A.I(q,A.u(q).k("I<1>"))),s=A.eM(s,s.r,A.u(s).c),p=u.N,o=u.X,n=a2.x1,m=s.$ti.c,l=u.k;s.t();){k=s.d
if(k==null)k=m.a(k)
if(k>>>0!==k||k>=n.length)return A.a(n,k)
j=n[k]
i=t.h(0,k)
h=r.h(0,k)
if(h==null)h=0
g=i==null?null:i.a
f=j.as||(h&1)!==0
e=j.at||(h&2)!==0
d=j.ax||(h&4)!==0
if(q.v(k)){c=q.h(0,k)
c.toString
if(J.an(c)>2e5)A.d(B.b3)
b=A.ae(c,!1,l)
b.$flags=3
c=new A.fx()}else c=j.ay
if(g==null)a=j.ch
else{a=g.b
A.bY(a2,A.dC(["displayAuthor",g.c,"displayDate",g.d],p,o),"display",null)
i.toString
a0=g.a
B.f.a0(new Uint8Array(A.a0(a0)))
a1=new A.ia(a)
if(a.length<=15)a=a0.length!==39
else a=!0
if(a)A.d(A.au("Invalid Word display-field revision.",null))
a=a1}B.a.j(n,k,new A.c6(j.a,j.b,j.c,j.d,j.e,j.f,j.r,j.w,j.x,j.y,j.z,j.Q,f,e,d,c,a))}},
rC(a,b){var t,s,r,q,p,o,n,m=null,l=u.nh.a(b.h(0,"numberingRevisionRecord")),k=J.k(b.h(0,"numberingInserted"),!0),j=l==null
if(j&&!k)return m
t=j?m:new A.M(l,A.y(l))
s=t==null
if(s)r=m
else{t.m(0,1)
q=t.a
if(0>=q.length)return A.a(q,0)
r=q[0]!==0}p=s?m:A.tL(t)
if(r===!0&&p==null||s)a.d.i(0,B.o)
q=u.N
o=u.X
n=A.m(q,o)
if(!s)n.C(0,A.dC(["numberingAuthor",t.n(2),"numberingDate",t.p(4)],q,o))
A.bY(a,n,"numbering",m)
if(!j)B.f.a0(new Uint8Array(A.a0(l)))
if(!j&&l.length!==128)A.d(B.bi)
return new A.iu()},
mB(a,b,c,d,e){var t,s,r,q,p,o,n,m,l,k,j,i
A.tY(b)
if(e)A.rG(a,b,c,d)
A.t(b.h(0,"sectionSaveId"))
t=A.t(b.h(0,"width"))
s=A.t(b.h(0,"height"))
r=A.t(b.h(0,"top"))
q=A.t(b.h(0,"bottom"))
p=A.t(b.h(0,"left"))
o=A.t(b.h(0,"right"))
n=A.t(b.h(0,"gutter"))
m=A.t(b.h(0,"header"))
l=A.t(b.h(0,"footer"))
k=A.t(b.h(0,"columnsSpace"))
J.k(b.h(0,"landscape"),!0)
J.k(b.h(0,"titlePage"),!0)
A.t(b.h(0,"columns"))
j=A.t(b.h(0,"breakKind"))
if(j==null)j=2
if(!(j>=0&&j<5))return A.a(B.o0,j)
i=new A.dy(d,t,s,r,q,p,o,n,m,l,k)
A.uP(i)
return i},
rG(a,b,c,d){var t,s=u.h9.a(b.h(0,"_oldSection")),r=J.k(b.h(0,"sectionRevisionMarked"),!0),q=s==null
if(q&&!r)return null
t=!q&&!J.k(s.h(0,"_unsupportedSection"),!0)
if(!r||!t)a.d.i(0,B.o)
if(!q)A.mB(a,s,c,d,!1)
if(r)A.bY(a,b,"sectionRevision","sectionSaveId")
return new A.iE()},
bY(a,b,c,d){var t,s,r,q=A.t(b.h(0,c+"Author")),p=A.t(b.h(0,c+"Date"))
if(q!=null&&q>=0&&q<a.ax.length){t=a.ax
if(q>>>0!==q||q>=t.length)return A.a(t,q)
s=t[q]}else s=null
r=A.oU(p)
if(s==null||r==null)a.d.i(0,B.o)
return new A.ek(s,r,q,p,A.t(b.h(0,d==null?c+"SaveId":d)),A.t(b.h(0,c+"Reason")))},
os(a,b){var t,s,r,q,p="symbolCharacterCode",o="symbolFontIndex",n=u.h9.a(b.h(0,"_oldCharacter")),m=J.k(b.h(0,"characterRevisionMarked"),!0),l=n==null
if(l&&!m)return null
t=!l
s=!1
if(t)if(n.h(0,p)!=null||b.h(0,p)!=null){r=!J.k(n.h(0,"special"),b.h(0,"special"))||!J.k(n.h(0,o),b.h(0,o))||!J.k(n.h(0,p),b.h(0,p))
s=r}q=!J.k(l?null:n.h(0,"_unsupportedCharacter"),!0)&&!s
if(!m||!t||!q)a.d.i(0,B.o)
l=l?null:a.bh(n)
r=m?A.bY(a,b,"characterRevision","formattingSaveId"):B.bU
return new A.fu(l,r,m,q&&t)},
rE(a,b){var t,s,r=u.h9.a(b.h(0,"_oldParagraph")),q=r==null?null:A.aN(r,u.N,u.X),p=q==null,o=!p
if(o)A.om(a,q,B.q)
t=J.k(b.h(0,"paragraphRevisionMarked"),!0)
if(p&&!t)return null
s=J.k(p?null:q.h(0,"_unsupportedParagraph"),!0)
if(!t||!o||s)a.d.i(0,B.o)
if(!p){p=A.t(q.h(0,"styleIndex"))
a.bI(q,p==null?0:p)}if(t)A.bY(a,b,"paragraphRevision","paragraphSaveId")
return new A.iB(t)},
or(a,b,c){var t,s,r=a.a.b2(b),q=r.br(b),p=a.w
p===$&&A.f()
t=p.cw(q)
p=r.d?1:2
if(t.b-q<p)throw A.b(B.b7)
p=A.aN(c,u.N,u.X)
s=A.a6(t.d,u.B)
B.a.C(s,a.ck(r))
A.f4(s,p,c,a.c,a.d,c,!0,new A.kH(a,c))
return p},
rD(a,b,c){var t,s,r,q,p,o,n,m=null
if(A.rH(a,b)){t=a.d
t.i(0,B.nw)
t.i(0,B.o)
return m}s=A.or(a,b,c)
r=J.k(s.h(0,"inserted"),!0)
q=J.k(s.h(0,"deleted"),!0)
t=a.bh(s)
p=r?A.bY(a,s,"insertion",m):m
o=q?A.bY(a,s,"deletion",m):m
n=A.os(a,s)
A.t(s.h(0,"formattingSaveId"))
return new A.iC(t,r,q,p,o,n)},
rH(a,b){var t,s,r,q,p,o,n,m=!0
if(b>0){t=a.a
s=t.e
s===$&&A.f()
if(b===s-1){t=t.f
t===$&&A.f()
if(t===s){t=a.R
t===$&&A.f()
if(!(b>=0&&b<t.length))return A.a(t,b)
if(t[b]===13){t=a.w
t===$&&A.f()
if(t.b==null)if(t.a.length!==0){m=a.x
m===$&&A.f()
m=m.b!=null||m.a.length===0}}}}}if(m)return!1
m=a.a
r=m.b2(b)
if(b>r.a){m=m.f
m===$&&A.f()
m=r.b!==m||r.e!==0}else m=!0
if(m)return!1
q=r.d?1:2
p=r.br(b)
m=a.w
m===$&&A.f()
o=B.a.gK(m.a)
if(o.b!==p||m.c!==p||o.a>p-q)return!1
m=a.x
m===$&&A.f()
n=B.a.gK(m.a)
if(n.a<=p){t=p+q
m=n.b===t&&m.c===t}else m=!1
return m},
f6(a0,a1,a2,a3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b=A.y(a0),a=A.h([],u.G)
for(t=a0.length,s=A.ak(a0),r=s.k("J.E"),s=s.k("cS<J.E>"),q=a2!=null,p=t-2,o=t-1,n=0;n<t;){m=t-n
if(m<=2){l=new A.cS(a0,n,null,s)
l.eI(a0,n,null,r)
l=l.ae(0,new A.lw())}else l=!1
if(l)break
if(m===1&&a.length!==0&&q){a2.$0()
break}if(++a1.a>5e5)A.d(B.u)
if(n>=0)l=n>p
else l=!0
if(l)A.d(B.b)
k=b.getUint16(n,!0)
n+=2
j=k>>>13
A:{if(0===j||1===j){l=1
break A}if(2===j||4===j||5===j){l=2
break A}if(3===j){l=4
break A}if(7===j){l=3
break A}l=0
break A}if(j===6)if(k===54792||k===54790){if(n>=0)l=n>p
else l=!0
if(l)A.d(B.b)
i=b.getUint16(n,!0)
if(i<1)throw A.b(B.fF)
h=i+1
g=2}else{l=n>=0
if(l)f=n>o
else f=!0
if(f)A.d(B.b)
if(!(n>=0&&n<t))return A.a(a0,n)
f=a0[n]
h=f+1
if(k===50709){if(l)l=n>o
else l=!0
if(l)A.d(B.b)
l=f===255}else l=!1
if(l){l=n+1
f=l>o
if(f)A.d(B.b)
if(!(l<t))return A.a(a0,l)
e=a0[l]
if(e>64)throw A.b(B.be)
d=n+2+e*4
l=d>o
if(l)A.d(B.b)
if(!(d<t))return A.a(a0,d)
c=a0[d]
if(c>64)throw A.b(B.be)
h=d+1+c*3-n}g=1}else{h=l
g=0}if(n<0||h<0||n>t-h)A.d(B.b)
l=n+g
f=h-g
if(l<0||f<0||l>t-f)A.d(B.b)
l=A.B(a0,l,l+f)
B.a.i(a,new A.ag(k,new A.M(l,A.y(l))))
n+=h
if(a3)if(k!==25707)l=k===26182&&a.length===1
else l=!0
else l=!1
if(l)break}return a},
u6(a,b){var t
switch(a){case 0:t=!1
break
case 1:t=!0
break
case 128:t=J.k(b,!0)
break
case 129:t=!J.k(b,!0)
break
default:t=A.d(B.iE)}return t},
cm(a){var t,s
a.m(0,1)
t=a.a
if(0>=t.length)return A.a(t,0)
s=t[0]
if(s>1)throw A.b(B.l)
return s!==0},
mK(a){if(a>=17)throw A.b(B.ax)
return B.O[a]},
ls(a){var t,s,r,q
a.m(3,1)
t=a.a
if(3>=t.length)return A.a(t,3)
s=t[3]
if(s===255)return null
if(s!==0)throw A.b(B.fX)
a.m(0,1)
r=t[0]
a.m(1,1)
q=t[1]
a.m(2,1)
return new A.X(A.h([r,q,t[2]],u.t),u.nJ.a(new A.lt()),u.k5).ba(0).toUpperCase()},
f4(a3,a4,a5,a6,a7,a8,a9,b0){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a="characterStyle",a0=a8==null?a5:a8,a1=a5,a2=new A.ll(a4)
for(i=J.at(a3),h=u.N,g=u.X,f=b0==null;i.t();){t=i.gA()
if((t.a>>>10&7)!==2)continue
if(++a6.b>2e6)A.d(B.u)
try{s=t.b
r=B.cJ.h(0,t.a)
if(r!=null){e=s
d=0>e.a.length-1
if(d)A.d(B.b)
e=e.a
if(0>=e.length)return A.a(e,0)
a4.j(0,r,A.u6(e[0],J.di(a1,r)))
continue}switch(t.a){case 27145:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
a4.j(0,"symbolFontIndex",e.b.getUint16(0,!0))
e=s
d=2>e.a.length-2
if(d)A.d(B.b)
a4.j(0,"symbolCharacterCode",e.b.getUint16(2,!0))
a4.j(0,"special",!0)
break
case 10814:e=s
d=0>e.a.length-1
if(d)A.d(B.b)
e=e.a
if(0>=e.length)return A.a(e,0)
q=e[0]
p=B.oH.h(0,q)
if(p==null)throw A.b(B.fs)
a4.j(0,"underline",!J.k(q,0))
a4.j(0,"underlineStyle",p)
break
case 19011:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
o=e.b.getUint16(0,!0)
e=o
if(typeof e!=="number")return e.S()
if(!(e<2)){e=o
if(typeof e!=="number")return e.M()
e=e>3276}else e=!0
if(e)throw A.b(B.hc)
a4.j(0,"fontSize",o)
break
case 19023:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
a4.j(0,"fontIndex",e.b.getInt16(0,!0))
break
case 19024:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
a4.j(0,"eastAsianFontIndex",e.b.getInt16(0,!0))
break
case 19025:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
a4.j(0,"nonAsciiFontIndex",e.b.getInt16(0,!0))
break
case 19038:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
a4.j(0,"complexScriptFontIndex",e.b.getInt16(0,!0))
break
case 18992:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
n=e.b.getUint16(0,!0)
if(f)a7.i(0,B.i)
else{e=A.mj(h,g)
e.C(0,a0)
m=e
J.bg(m,b0.$1(n))
a1=m
a2.$1(a1)}a4.j(0,a,n)
break
case 10818:e=s
d=0>e.a.length-1
if(d)A.d(B.b)
e=e.a
if(0>=e.length)return A.a(e,0)
e=e[0]
if(e>=17)A.d(B.ax)
if(!(e<17))return A.a(B.O,e)
a4.j(0,"color",B.O[e])
break
case 26736:a4.j(0,"color",A.ls(s))
break
case 10764:e=s
d=0>e.a.length-1
if(d)A.d(B.b)
e=e.a
if(0>=e.length)return A.a(e,0)
e=e[0]
if(e>=17)A.d(B.ax)
if(!(e<17))return A.a(B.O,e)
a4.j(0,"highlight",B.O[e])
break
case 10824:e=s
d=0>e.a.length-1
if(d)A.d(B.b)
e=e.a
if(0>=e.length)return A.a(e,0)
l=e[0]
e=l
if(typeof e!=="number")return e.M()
if(e>2)throw A.b(B.eN)
a4.j(0,"verticalAlign",l)
break
case 18501:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
k=e.b.getInt16(0,!0)
e=k
if(typeof e!=="number")return e.S()
if(!(e<-3168)){e=k
if(typeof e!=="number")return e.M()
e=e>3168}else e=!0
if(e)throw A.b(B.hW)
a4.j(0,"position",k)
break
case 18507:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
j=e.b.getInt16(0,!0)
e=j
if(typeof e!=="number")return e.S()
if(!(e<0)){e=j
if(typeof e!=="number")return e.M()
e=e>3276}else e=!0
if(e)throw A.b(B.iR)
a4.j(0,"kerning",j)
break
case 34880:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
e=e.b.getInt16(0,!0)
if(e<-31680||e>31680)A.d(B.D)
a4.j(0,"spacing",e)
break
case 10883:e=s
d=0>e.a.length-1
if(d)A.d(B.b)
e=e.a
if(0>=e.length)return A.a(e,0)
c=e[0]
if(c>1)A.d(B.l)
a4.j(0,"_oldCharacter",c!==0?A.mN(a4):null)
break
case 51799:case 51849:A.ln(s,a4,"character")
break
case 51810:a4.j(0,"displayFieldRevision",A.tj(s))
break
case 26645:e=s
d=0>e.a.length-4
if(d)A.d(B.b)
a4.j(0,"formattingSaveId",e.b.getUint32(0,!0))
break
case 26646:e=s
d=0>e.a.length-4
if(d)A.d(B.b)
a4.j(0,"insertionSaveId",e.b.getUint32(0,!0))
break
case 26647:e=s
d=0>e.a.length-4
if(d)A.d(B.b)
a4.j(0,"deletionSaveId",e.b.getUint32(0,!0))
break
case 18439:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
a4.j(0,"insertionReason",e.b.getUint16(0,!0))
break
case 18535:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
a4.j(0,"deletionReason",e.b.getUint16(0,!0))
break
case 18436:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
a4.j(0,"insertionAuthor",e.b.getUint16(0,!0))
break
case 18531:e=s
d=0>e.a.length-2
if(d)A.d(B.b)
a4.j(0,"deletionAuthor",e.b.getUint16(0,!0))
break
case 26629:e=s
d=0>e.a.length-4
if(d)A.d(B.b)
a4.j(0,"insertionDate",e.b.getUint32(0,!0))
break
case 26724:e=s
d=0>e.a.length-4
if(d)A.d(B.b)
a4.j(0,"deletionDate",e.b.getUint32(0,!0))
break
case 10803:a1=a0
a2.$1(a0)
a4.j(0,a,10)
break
case 27139:e=s
d=0>e.a.length-4
if(d)A.d(B.b)
a4.j(0,"pictureLocation",e.b.getInt32(0,!0))
break
case 2054:e=s
d=0>e.a.length-1
if(d)A.d(B.b)
e=e.a
if(0>=e.length)return A.a(e,0)
c=e[0]
if(c>1)A.d(B.l)
a4.j(0,"data",c!==0)
break
case 2058:e=s
d=0>e.a.length-1
if(d)A.d(B.b)
e=e.a
if(0>=e.length)return A.a(e,0)
c=e[0]
if(c>1)A.d(B.l)
a4.j(0,"ole2",c!==0)
break
case 2134:e=s
d=0>e.a.length-1
if(d)A.d(B.b)
e=e.a
if(0>=e.length)return A.a(e,0)
c=e[0]
if(c>1)A.d(B.l)
a4.j(0,"object",c!==0)
break
case 18541:case 18547:case 18548:case 19009:case 26638:case 2050:break
default:a4.j(0,"_unsupportedCharacter",!0)
a7.i(0,B.i)}}catch(b){if(A.a4(b) instanceof A.c)a7.i(0,B.aK)
else throw b}}},
d9(m5,m6,m7,m8,m9,n0){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8,b9,c0,c1,c2,c3,c4,c5,c6,c7,c8,c9,d0,d1,d2,d3,d4,d5,d6,d7,d8,d9,e0,e1,e2,e3,e4,e5,e6,e7,e8,e9,f0,f1,f2,f3,f4,f5,f6,f7,f8,f9,g0,g1,g2,g3,g4,g5,g6,g7,g8,g9,h0,h1,h2,h3,h4,h5,h6,h7,h8,h9,i0,i1,i2,i3,i4,i5,i6,i7=null,i8="inTable",i9="tableDepth",j0="rowHeader",j1="tableRowHeight",j2="tableCantSplit",j3="tableCantSplit90",j4="tableDefinition",j5="tableRevisionUnknownProperties",j6="tableBorders",j7="tableMargins",j8="cellMargins",j9="cellAlignment",k0="tableDxaLeft",k1="tableOrigin",k2="tableGapHalf",k3=0,k4=J.am(m5),k5=u.J,k6=u.e,k7=u.h,k8=u.t,k9=u.q,l0=u.d,l1=u.z,l2=u.b1,l3=u.gt,l4=u.S,l5=u.F,l6=u.c_,l7=u.I,l8=u.cM,l9=u.bn,m0=u.hX,m1=n0!=null,m2=A.u(m6).k("cL<1,2>"),m3=u.N,m4=u.X
for(;;){h3=k3
h4=k4.gl(m5)
if(typeof h3!=="number")return h3.S()
if(!(h3<h4))break
A:{t=k4.h(m5,k3)
if((t.a>>>10&7)!==1&&(t.a>>>10&7)!==5)break A
if(++m7.b>2e6)A.d(B.u)
try{A.u7(t,m6)
if(A.t1(t,m6))break A
s=t.b
B:{r=t.a
if(17920===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
q=h3.b.getUint16(0,!0)
if(m1){p=A.m(m3,m4)
for(h3=new A.cL(m6,m6.r,m6.e,m2);h3.t();){h4=h3.d
h4.toString
o=h4
if(B.pD.q(0,o.a)||B.e.aR(o.a,"table")||B.e.aR(o.a,"cell")||B.e.aR(o.a,"paragraphRevision"))J.dj(p,o.a,o.b)}n=p
m6.W(0)
m6.C(0,n0.$1(q))
m6.C(0,n)}m6.j(0,"styleIndex",q)
break B}if(9828===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,"_oldParagraph",h5!==0?A.mN(m6):i7)
break B}if(50751===r||50799===r){A.ln(s,m6,"paragraph")
break B}if(25703===r){h3=s
h4=0>h3.a.length-4
if(h4)A.d(B.b)
m6.j(0,"paragraphSaveId",h3.b.getUint32(0,!0))
break B}if(9283===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,"numberingInserted",h5!==0)
break B}if(50757===r){m6.j(0,"numberingRevisionRecord",A.tM(s))
break B}if(9219===r||9313===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
m=h3[0]
h3=m
if(typeof h3!=="number")return h3.M()
if(h3>9)throw A.b(B.iz)
m6.j(0,"alignment",m)
h3=m
if(typeof h3!=="number")return h3.M()
if(h3>4)m8.i(0,B.i)
break B}if(9221===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,"keepTogether",h5!==0)
break B}if(9222===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,"keepNext",h5!==0)
break B}if(9223===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,"pageBreakBefore",h5!==0)
break B}if(9238===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
l=h5!==0
m6.j(0,i8,l)
if(!l)m6.j(0,i9,0)
else{h3=A.t(m6.h(0,i9))
if((h3==null?0:h3)===0)m6.j(0,i9,1)}break B}if(9239===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,"rowEnd",h5!==0)
break B}if(9291===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,"innerCellEnd",h5!==0)
break B}if(9292===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,"innerRowEnd",h5!==0)
break B}if(26185===r){h3=s
h4=0>h3.a.length-4
if(h4)A.d(B.b)
k=h3.b.getUint32(0,!0)
h3=k
if(typeof h3!=="number")return h3.M()
if(h3>63)throw A.b(B.hE)
m6.j(0,i9,k)
m6.j(0,i8,!J.k(k,0))
break B}if(26186===r){h3=A.t(m6.h(0,i9))
if(h3==null)h3=0
h4=s
h6=0>h4.a.length-4
if(h6)A.d(B.b)
j=h3+h4.b.getInt32(0,!0)
h3=j
if(typeof h3!=="number")return h3.S()
if(!(h3<0)){h3=j
if(typeof h3!=="number")return h3.M()
h3=h3>63}else h3=!0
if(h3)throw A.b(B.iH)
m6.j(0,i9,j)
m6.j(0,i8,!J.k(j,0))
break B}if(13316===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,j0,h5!==0)
break B}if(13928===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
if(h5!==0){A.t(m6.h(0,j1))
if(A.b5(m6.h(0,j2))==null)A.b5(m6.h(0,j3))
h3=J.k(m6.h(0,j0),!0)
h4=k9.a(m6.h(0,j4))
h4=(h4==null?i7:h4.b.length!==0)===!0&&!J.k(m6.h(0,j5),!0)
h4=new A.hj(new A.iI(h3),h4)
h3=h4}else h3=i7
m6.j(0,"tableRevisionSnapshot",h3)
m6.Z(0,"tableRevisionUnsupportedOperations")
break B}if(54887===r){A.ln(s,m6,"table")
break B}if(13315===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,j3,h5!==0)
break B}if(13414===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,j2,h5!==0)
break B}if(37895===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
i=h3.b.getInt16(0,!0)
h3=i
if(typeof h3!=="number")return h3.S()
if(!(h3<-31680)){h3=i
if(typeof h3!=="number")return h3.M()
h3=h3>31680}else h3=!0
if(h3)throw A.b(B.f6)
m6.j(0,j1,i)
break B}if(22074===r){A.tU(m6)
h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
m6.j(0,"tableStyleId",h3.b.getUint16(0,!0))
break B}if(29801===r){h3=s
h4=0>h3.a.length-4
if(h4)A.d(B.b)
m6.j(0,"tableGroup",h3.b.getUint32(0,!0))
m8.i(0,B.i)
break B}if(22027===r||22116===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
h=h3.b.getUint16(0,!0)
h3=h
if(typeof h3!=="number")return h3.M()
if(h3>1)throw A.b(B.eP)
h3=t.a===22027?"tableRtl":"tableRtl90"
m6.j(0,h3,!J.k(h,0))
break B}if(21504===r||21642===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
g=h3.b.getUint16(0,!0)
h3=g
if(typeof h3!=="number")return h3.M()
if(h3>2)throw A.b(B.eS)
h3=t.a===21504?"tablePhysicalAlignment":"tableAlignment"
m6.j(0,h3,g)
break B}if(13845===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
h5=h3[0]
if(h5>1)A.d(B.l)
m6.j(0,"tableAutoFit",h5!==0)
break B}if(13837===r){h3=t.a
h4=s
h6=0>h4.a.length-1
if(h6)A.d(B.b)
h4=h4.a
if(0>=h4.length)return A.a(h4,0)
m6.j(0,"tablePosition"+h3,h4[0]&240)
break B}if(13413===r){h3=t.a
h4=s
h6=0>h4.a.length-1
if(h6)A.d(B.b)
h4=h4.a
if(0>=h4.length)return A.a(h4,0)
h5=h4[0]
if(h5>1)A.d(B.l)
h4=h5!==0?1:0
m6.j(0,"tablePosition"+h3,h4)
break B}if(37902===r||37903===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
f=h3.b.getInt16(0,!0)
h3=f
if(typeof h3!=="number")return h3.S()
if(!(h3<-31679)){h3=f
if(typeof h3!=="number")return h3.M()
h3=h3>31681}else h3=!0
if(h3)throw A.b(B.hY)
m6.j(0,"tablePosition"+t.a,f)
break B}if(37904===r||37905===r||37918===r||37919===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
e=h3.b.getUint16(0,!0)
h3=e
if(typeof h3!=="number")return h3.M()
if(h3>31680)throw A.b(B.jG)
m6.j(0,"tablePosition"+t.a,e)
break B}if(29706===r){h3=s
h4=2>h3.a.length-2
if(h4)A.d(B.b)
m6.j(0,"tableStyleOptions",h3.b.getUint16(2,!0))
break B}if(54789===r||54803===r){d=A.m(l1,l1)
c=m0.a(m6.h(0,j6))
if(c!=null)J.bg(d,c)
J.bg(d,A.oS(s,t.a===54789))
m6.j(0,j6,A.V(d,k5,k6))
break B}if(54834===r||54836===r){b=t.a===54836
a=null
a0=null
a1=null
a2=A.oT(s,!1,b)
a=a2.a
a0=a2.b
a1=a2.c
if(b){a3=A.m(l1,l1)
a4=l9.a(m6.h(0,j7))
if(a4!=null)J.bg(a3,a4)
J.bg(a3,a1)
m6.j(0,j7,A.V(a3,l0,l7))}else{A.hs(s,m6)
a5=A.m(l4,l6)
a6=l8.a(m6.h(0,j8))
if(a6!=null)J.bg(a5,a6)
a7=a5
a8=a
for(;;){h3=a8
h4=a0
if(typeof h3!=="number")return h3.S()
if(typeof h4!=="number")return A.a1(h4)
if(!(h3<h4))break
h3=a8
a9=A.m(l1,l1)
b0=J.di(a7,a8)
if(b0!=null)J.bg(a9,b0)
J.bg(a9,a1)
J.dj(a7,h3,A.V(a9,l0,l7))
h3=a8
if(typeof h3!=="number")return h3.I()
a8=h3+1}m6.j(0,j8,A.V(a7,l4,l6))}break B}if(30241===r||22050===r||30243===r||22052===r||22053===r){A.ta(t,m6)
break B}if(54828===r){if(s.a.length===3){h3=s
h4=2>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(2>=h3.length)return A.a(h3,2)
h3=h3[2]>2}else h3=!0
if(h3)throw A.b(B.e6)
b1=null
b2=null
b3=A.hs(s,m6)
b1=b3.a
b2=b3.b
b4=A.m(l1,l1)
b5=l5.a(m6.h(0,j9))
if(b5!=null)J.bg(b4,b5)
b6=b1
for(;;){h3=b6
h4=b2
if(typeof h3!=="number")return h3.S()
if(typeof h4!=="number")return A.a1(h4)
if(!(h3<h4))break
h3=b6
h4=s
h6=2>h4.a.length-1
if(h6)A.d(B.b)
h4=h4.a
if(2>=h4.length)return A.a(h4,2)
J.dj(b4,h3,h4[2])
h3=b6
if(typeof h3!=="number")return h3.I()
b6=h3+1}m6.j(0,j9,A.V(b4,l4,l4))
break B}if(54837===r){if(s.a.length!==5)throw A.b(B.fQ)
b7=null
b8=null
b9=A.hs(s,m6)
b7=b9.a
b8=b9.b
h3=s
h4=2>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(2>=h3.length)return A.a(h3,2)
h3=h3[2]
h4=s
h6=3>h4.a.length-2
if(h6)A.d(B.b)
c0=A.oZ(h3,h4.b.getInt16(3,!0),!1)
A.oD(m6,b7,b8,new A.aw(i7,B.E,i7,i7,c0,i7,i7,i7,B.y))
break B}if(54841===r){if(s.a.length===3){h3=s
h4=2>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(2>=h3.length)return A.a(h3,2)
h3=h3[2]>1}else h3=!0
if(h3)throw A.b(B.dV)
c1=null
c2=null
c3=A.hs(s,m6)
c1=c3.a
c2=c3.b
h3=c1
h4=c2
h6=s
h7=2>h6.a.length-1
if(h7)A.d(B.b)
h6=h6.a
if(2>=h6.length)return A.a(h6,2)
A.oD(m6,h3,h4,new A.aw(i7,B.E,i7,h6[2]!==0,i7,i7,i7,i7,B.y))
break B}if(54816===r||54831===r){c4=t.a===54816
c5=k9.a(m6.h(0,j4))
c6=c4?4:8
h3=s.a
h4=c6
if(typeof h4!=="number")return A.a1(h4)
if(h3.length!==3+h4||c5==null)throw A.b(B.an)
h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
c7=h3[0]
h3=s
h4=1>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(1>=h3.length)return A.a(h3,1)
c8=h3[1]
h3=s
h4=2>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(2>=h3.length)return A.a(h3,2)
c9=h3[2]
h3=c7
h4=c5.b.length
if(typeof h3!=="number")return h3.b3()
h6=!0
if(!(h3>=h4)){h3=c8
h4=c7
if(typeof h3!=="number")return h3.S()
if(typeof h4!=="number")return A.a1(h4)
if(!(h3<h4)){h3=c8
h4=c5.b.length
if(typeof h3!=="number")return h3.M()
h4=h3>h4
h3=h4}else h3=h6}else h3=h6
if(h3)throw A.b(B.an)
h3=c9
h4=c4?15:63
if(typeof h3!=="number")return h3.M()
if(h3>h4){h3=k3
if(typeof h3!=="number")return h3.I()
if(h3+1<k4.gl(m5)){h3=k3
if(typeof h3!=="number")return h3.I()
h8=k4.h(m5,h3+1)}else h8=i7
d0=h8
h3=!0
if(c4)if(!(!J.k(c9,16)&&!J.k(c9,32))){h4=s
h6=3>h4.a.length-4
if(h6)A.d(B.b)
if(h4.b.getUint32(3,!0)===4294967295){h4=d0
if((h4==null?i7:h4.a)===54831)if(d0.b.a.length===11){h4=d0.b
h6=0>h4.a.length-1
if(h6)A.d(B.b)
h4=h4.a
if(0>=h4.length)return A.a(h4,0)
if(h4[0]===c7){h4=d0.b
h6=1>h4.a.length-1
if(h6)A.d(B.b)
h4=h4.a
if(1>=h4.length)return A.a(h4,1)
if(h4[1]===c8){h4=d0.b
h6=2>h4.a.length-1
if(h6)A.d(B.b)
h4=h4.a
if(2>=h4.length)return A.a(h4,2)
if(h4[2]===c9){h4=d0.b
h6=3>h4.a.length-4
if(h6)A.d(B.b)
if(h4.b.getUint32(3,!0)===4294967295){h3=d0.b
h4=7>h3.a.length-4
if(h4)A.d(B.b)
h3=h3.b.getUint32(7,!0)!==4294967295}}}}}}}if(h3)throw A.b(B.an)
m8.i(0,B.nC)
break A}h3=s
h4=A.A(c6)
if(h4<0||3>h3.a.length-h4)A.d(B.b)
h3=A.B(h3.a,3,3+h4)
d1=A.lC(new A.M(h3,A.y(h3)),c4)
if(d1==null)break A
d2=A.m(k5,k6)
d3=0
for(;;){h3=d3
h4=c4?4:6
if(typeof h3!=="number")return h3.S()
if(!(h3<h4))break
h3=c9
h4=d3
if(typeof h4!=="number")return A.a1(h4)
h4=B.c.a_(1,h4)
if(typeof h3!=="number")return h3.bV()
if((h3&h4)>>>0!==0){h3=d3
if(typeof h3!=="number")return h3.S()
if(h3<4)h3=d3
else{h3=d3
if(typeof h3!=="number")return h3.I()
h3+=2}J.dj(d2,B.a.h(B.aP,h3),d1)}h3=d3
if(typeof h3!=="number")return h3.I()
d3=h3+1}d4=d2
h3=c5.a
h4=c5.b
d5=A.h([],k7)
d6=0
for(;;){h6=d6
h7=c5.b.length
if(typeof h6!=="number")return h6.S()
if(!(h6<h7))break
h6=d6
h7=c5.c.length
if(typeof h6!=="number")return h6.S()
h6=h6<h7?B.a.h(c5.c,d6):B.x
h7=d6
h9=c7
if(typeof h7!=="number")return h7.b3()
if(typeof h9!=="number")return A.a1(h9)
if(h7>=h9){h7=d6
h9=c8
if(typeof h7!=="number")return h7.S()
if(typeof h9!=="number")return A.a1(h9)
h9=h7<h9
h7=h9}else h7=!1
J.aW(d5,A.bC(h6,h7?new A.aw(i7,d4,i7,i7,i7,i7,i7,i7,B.y):B.x))
h6=d6
if(typeof h6!=="number")return h6.I()
d6=h6+1}m6.j(0,j4,new A.bX(h3,h4,d5))
break B}if(38401===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
d7=h3.b.getInt16(0,!0)
m6.j(0,k0,d7)
h3=d7
h4=A.t(m6.h(0,k2))
if(h4==null)h4=0
if(typeof h3!=="number")return h3.aS()
m6.j(0,k1,h3-h4)
break B}if(38402===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
d8=h3.b.getInt16(0,!0)
h3=d8
if(typeof h3!=="number")return h3.S()
if(h3<0)throw A.b(B.hN)
i0=A.t(m6.h(0,k0))
if(i0==null){h3=A.t(m6.h(0,k1))
if(h3==null)h3=0
h4=A.t(m6.h(0,k2))
i0=h3+(h4==null?0:h4)}d9=i0
m6.j(0,k2,d8)
m6.j(0,k0,d9)
h3=d9
h4=d8
if(typeof h3!=="number")return h3.aS()
if(typeof h4!=="number")return A.a1(h4)
m6.j(0,k1,h3-h4)
break B}if(33807===r||33886===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
h3=h3.b.getInt16(0,!0)
if(h3<-31680||h3>31680)A.d(B.D)
m6.j(0,"leftIndent",h3)
break B}if(33806===r||33885===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
h3=h3.b.getInt16(0,!0)
if(h3<-31680||h3>31680)A.d(B.D)
m6.j(0,"rightIndent",h3)
break B}if(33809===r||33888===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
h3=h3.b.getInt16(0,!0)
if(h3<-31680||h3>31680)A.d(B.D)
m6.j(0,"firstIndent",h3)
break B}if(42003===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
h3=h3.b.getUint16(0,!0)
if(h3>31680)A.d(B.D)
m6.j(0,"before",h3)
break B}if(42004===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
h3=h3.b.getUint16(0,!0)
if(h3>31680)A.d(B.D)
m6.j(0,"after",h3)
break B}if(25618===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
h3=h3.b.getInt16(0,!0)
if(h3<-31680||h3>31680)A.d(B.D)
m6.j(0,"lineSpacing",h3)
h3=s
h4=2>h3.a.length-2
if(h4)A.d(B.b)
e0=h3.b.getUint16(2,!0)
h3=e0
if(typeof h3!=="number")return h3.M()
if(h3>1)throw A.b(B.j2)
m6.j(0,"lineMultiple",J.k(e0,1))
break B}if(9792===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
e1=h3[0]
h3=e1
if(typeof h3!=="number")return h3.M()
if(h3>9)throw A.b(B.h0)
m6.j(0,"outline",e1)
break B}if(17931===r){h3=s
h4=0>h3.a.length-2
if(h4)A.d(B.b)
e2=h3.b.getInt16(0,!0)
h3=e2
if(typeof h3!=="number")return h3.S()
if(!(h3<-2047)){h3=e2
if(typeof h3!=="number")return h3.M()
h3=h3>2047}else h3=!0
if(h3)throw A.b(B.iy)
m6.j(0,"listId",e2)
break B}if(9738===r){h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
m6.j(0,"listLevel",h3[0])
break B}if(50701===r||50709===r){h3=l3.a(m6.h(0,"tabs"))
if(h3==null)h3=B.aQ
m6.j(0,"tabs",A.tb(s,h3,t.a===50709,m7))
break B}if(17453===r||50765===r){m6.j(0,"shading",A.mM(s,m8,t.a===17453))
break B}h3=r
if(typeof h3!=="number")return h3.b3()
if(h3>=25636){h3=r
if(typeof h3!=="number")return h3.cV()
h3=h3<=25640}else h3=!1
h4=!0
if(!h3)if(26153!==r){h3=r
if(typeof h3!=="number")return h3.b3()
if(h3>=50766){h3=r
if(typeof h3!=="number")return h3.cV()
h3=h3<=50771}else h3=!1}else h3=h4
else h3=h4
if(h3){e3=t.a<32768
if(t.a===26153)i1=5
else{h3=t.a
i1=h3-(e3?25636:50766)}e4=i1
e5=A.oR(s,e3)
if(e5==null)break A
e6=A.m(l1,l1)
e7=l2.a(m6.h(0,"borders"))
if(e7!=null)J.bg(e6,e7)
J.dj(e6,B.a.h(B.aO,e4),e5)
m6.j(0,"borders",A.V(e6,l0,k6))
break B}if(54793===r){A.oC(s,m6,m7,m8,0,!0,!1)
break B}if(54802===r||54806===r||54796===r||54896===r||54897===r||54898===r){e8=null
e9=t.a
C:{if(54806===e9||54897===e9){e8=22
break C}if(54796===e9||54898===e9){e8=44
break C}e8=0
break C}f0=e8
A.oC(s,m6,m7,m8,f0,!1,t.a>=54896)
break B}if(54792===r){f1=k9.a(m6.h(0,j4))
h3=s
h4=0>h3.a.length-1
if(h4)A.d(B.b)
h3=h3.a
if(0>=h3.length)return A.a(h3,0)
f2=h3[0]
h3=f2
if(typeof h3!=="number")return h3.M()
if(h3>63)throw A.b(B.dz)
h3=f2
if(typeof h3!=="number")return h3.I()
h3=(h3+1)*2
if(h3<0||1>s.a.length-h3)A.d(B.b)
f3=A.h([],k8)
f4=0
for(;;){h3=f4
h4=f2
if(typeof h3!=="number")return h3.cV()
if(typeof h4!=="number")return A.a1(h4)
if(!(h3<=h4))break
h3=s
h4=f4
if(typeof h4!=="number")return h4.ab()
h4=1+h4*2
if(!(h4<0))h6=h4>h3.a.length-2
else h6=!0
if(h6)A.d(B.b)
J.aW(f3,h3.b.getInt16(h4,!0))
h3=f4
if(typeof h3!=="number")return h3.I()
f4=h3+1}f5=f3
f6=1
for(;;){h3=f6
h4=J.an(f5)
if(typeof h3!=="number")return h3.S()
if(!(h3<h4))break
h3=J.di(f5,f6)
h4=f6
if(typeof h4!=="number")return h4.aS()
if(h3<J.di(f5,h4-1))throw A.b(B.jL)
h3=f6
if(typeof h3!=="number")return h3.I()
f6=h3+1}h3=f2
if(typeof h3!=="number")return h3.I()
f7=1+(h3+1)*2
h3=s.a
h4=f7
if(typeof h4!=="number")return A.a1(h4)
f8=h3.length-h4
h3=f8
if(typeof h3!=="number")return h3.L()
if(B.j.L(h3,20)!==0)throw A.b(B.iC)
f9=A.h([],k8)
g0=0
for(;;){h3=g0
h4=f2
if(typeof h3!=="number")return h3.S()
if(typeof h4!=="number")return A.a1(h4)
if(!(h3<h4))break
h3=g0
if(typeof h3!=="number")return h3.ab()
h4=f8
if(typeof h4!=="number")return A.a1(h4)
if(h3*20<h4){h3=s
h4=f7
h6=g0
if(typeof h6!=="number")return h6.ab()
if(typeof h4!=="number")return h4.I()
h6=h4+h6*20
if(!(h6<0))h4=h6>h3.a.length-2
else h4=!0
if(h4)A.d(B.b)
h3=h3.b.getUint16(h6,!0)}else h3=0
J.aW(f9,h3)
h3=g0
if(typeof h3!=="number")return h3.I()
g0=h3+1}g1=f9
if(J.pG(g1,new A.lm()))throw A.b(B.jN)
g2=A.h([],k7)
g3=0
for(;;){h3=g3
h4=f2
if(typeof h3!=="number")return h3.S()
if(typeof h4!=="number")return A.a1(h4)
if(!(h3<h4))break
g4=J.di(g1,g3)
h3=g4
if(typeof h3!=="number")return h3.aQ()
g5=B.j.T(h3,7)&3
h3=g5
if(typeof h3!=="number")return h3.M()
if(h3>2)throw A.b(B.bb)
g6=null
h3=g4
if(typeof h3!=="number")return h3.aQ()
switch(B.j.T(h3,2)&7){case 0:g6=B.bz
break
case 1:g6=B.kt
break
case 3:g6=B.ku
break
case 4:g6=B.kv
break
case 5:g6=B.kw
break
default:g6=A.d(B.hR)}g7=g6
g8=A.m(k5,k6)
g9=0
for(;;){h3=g9
if(typeof h3!=="number")return h3.S()
if(!(h3<4))break
h0=B.a.h(B.aP,g9)
h3=g3
if(typeof h3!=="number")return h3.ab()
h4=f8
if(typeof h4!=="number")return A.a1(h4)
if(h3*20<h4){h3=s
h4=f7
h6=g3
if(typeof h6!=="number")return h6.ab()
if(typeof h4!=="number")return h4.I()
h7=g9
if(typeof h7!=="number")return h7.ab()
h7=h4+h6*20+4+h7*4
if(!(h7<0))h4=h7>h3.a.length-4
else h4=!0
if(h4)A.d(B.b)
h3=A.B(h3.a,h7,h7+4)
i2=A.lC(new A.M(h3,A.y(h3)),!0)}else i2=B.kq
h1=i2
i3=h1
if(i3==null){h3=g3
h4=f1
h4=h4==null?i7:h4.c.length
if(h4==null)h4=0
if(typeof h3!=="number")return h3.S()
i3=h3<h4?B.a.h(f1.c,g3).b.h(0,h0):i7}h2=i3
if(h2!=null)J.dj(g8,h0,h2)
h3=g9
if(typeof h3!=="number")return h3.I()
g9=h3+1}h3=A.V(g8,k5,k6)
h4=B.a.h(B.a9,g5)
h6=g4
if(typeof h6!=="number")return h6.bV()
h7=g4
if(typeof h7!=="number")return h7.aQ()
h7=B.j.T(h7,9)
h9=g3
if(typeof h9!=="number")return h9.ab()
i4=f8
if(typeof i4!=="number")return A.a1(i4)
if(h9*20<i4){h9=s
i4=f7
i5=g3
if(typeof i5!=="number")return i5.ab()
if(typeof i4!=="number")return i4.I()
i5=i4+i5*20+2
if(!(i5<0))i4=i5>h9.a.length-2
else i4=!0
if(i4)A.d(B.b)
h9=h9.b.getInt16(i5,!0)}else h9=0
h9=A.oZ(h7&7,h9,!0)
h7=g4
if(typeof h7!=="number")return h7.bV()
i4=g4
if(typeof i4!=="number")return i4.bV()
J.aW(g2,new A.aw(i7,h3,h4,(h6&8192)!==0,h9,g7,(h7&4096)!==0,(i4&16384)!==0,B.y))
h3=g3
if(typeof h3!=="number")return h3.I()
g3=h3+1}m6.j(0,j4,new A.bX(f5,g1,g2))
m6.j(0,k1,J.n8(f5))
h3=J.n8(f5)
h4=A.t(m6.h(0,k2))
m6.j(0,k0,h3+(h4==null?0:h4))
break B}if((t.a>>>10&7)===1)m6.j(0,"_unsupportedParagraph",!0)
if((t.a>>>10&7)===5)m6.j(0,j5,!0)
m8.i(0,B.i)}}catch(i6){if(A.a4(i6) instanceof A.c){h3=t.a
if((h3>>>10&7)===5)throw i6
m8.i(0,B.aK)}else throw i6}}h3=k3
if(typeof h3!=="number")return h3.I()
k3=h3+1}},
tZ(a,b,c,d){var t,s,r,q,p,o,n,m,l,k,j=A.aN(d,u.N,u.X)
for(t=a.length,s=0;s<a.length;a.length===t||(0,A.w)(a),++s){r=a[s]
q=r.a
if((q>>>10&7)!==4)continue
if(++b.b>2e6)A.d(B.u)
if(A.t2(r,j,c))continue
p=r.b
switch(q){case 12297:q=0>p.a.length-1
if(q)A.d(B.b)
q=p.a
if(0>=q.length)return A.a(q,0)
o=q[0]
if(o>4)throw A.b(B.es)
j.j(0,"breakKind",o)
break
case 12317:q=0>p.a.length-1
if(q)A.d(B.b)
q=p.a
if(0>=q.length)return A.a(q,0)
n=q[0]
if(n!==1&&n!==2)throw A.b(B.fk)
j.j(0,"landscape",n===2)
break
case 12298:q=0>p.a.length-1
if(q)A.d(B.b)
q=p.a
if(0>=q.length)return A.a(q,0)
m=q[0]
if(m>1)A.d(B.l)
j.j(0,"titlePage",m!==0)
break
case 45087:q=0>p.a.length-2
if(q)A.d(B.b)
j.j(0,"width",p.b.getUint16(0,!0))
break
case 45088:q=0>p.a.length-2
if(q)A.d(B.b)
j.j(0,"height",p.b.getUint16(0,!0))
break
case 45089:q=0>p.a.length-2
if(q)A.d(B.b)
j.j(0,"left",p.b.getUint16(0,!0))
break
case 45090:q=0>p.a.length-2
if(q)A.d(B.b)
j.j(0,"right",p.b.getUint16(0,!0))
break
case 36899:q=0>p.a.length-2
if(q)A.d(B.b)
j.j(0,"top",p.b.getInt16(0,!0))
break
case 36900:q=0>p.a.length-2
if(q)A.d(B.b)
j.j(0,"bottom",p.b.getInt16(0,!0))
break
case 45093:q=0>p.a.length-2
if(q)A.d(B.b)
j.j(0,"gutter",p.b.getUint16(0,!0))
break
case 45079:q=0>p.a.length-2
if(q)A.d(B.b)
j.j(0,"header",p.b.getUint16(0,!0))
break
case 45080:q=0>p.a.length-2
if(q)A.d(B.b)
j.j(0,"footer",p.b.getUint16(0,!0))
break
case 36876:q=0>p.a.length-2
if(q)A.d(B.b)
j.j(0,"columnsSpace",p.b.getUint16(0,!0))
break
case 20491:q=0>p.a.length-2
if(q)A.d(B.b)
l=p.b.getUint16(0,!0)+1
if(l>44)throw A.b(B.eb)
j.j(0,"columns",l)
break
case 28730:q=0>p.a.length-4
if(q)A.d(B.b)
j.j(0,"sectionSaveId",p.b.getUint32(0,!0))
break
case 12857:q=0>p.a.length-1
if(q)A.d(B.b)
q=p.a
if(0>=q.length)return A.a(q,0)
m=q[0]
if(m>1)A.d(B.l)
j.j(0,"_oldSection",m!==0?A.mN(j):null)
break
case 53827:A.ln(p,j,"section")
break
default:j.j(0,"_unsupportedSection",!0)
c.i(0,B.i)}}for(t=["width","height"],q=t.length,s=0;s<q;++s){k=j.h(0,t[s])
if(A.hr(k))if(k<144||k>31680)throw A.b(B.e2)}return j},
d8(a,b){var t,s,r=a.a,q=r.e
q===$&&A.f()
for(r=r.Q,t=q,s=0;s<b;++s){r===$&&A.f()
if(!(s<r.length))return A.a(r,s)
t+=r[s]}return t},
d7(a,b,c,d,e){var t,s,r,q,p,o,n,m=a.a,l=m.a6(b),k=l.b
if(k===0)return null
if(k<4||B.c.L(k-4,c+4)!==0)throw A.b(B.dF)
t=B.c.V(k-4,c+4)
if(t>5e4)throw A.b(B.k9)
m=m.c
m===$&&A.f()
m=m.N(0,l.a,k)
s=A.y(m)
r=A.h([],u.t)
for(q=m.length-4,p=0;p<=t;++p){o=p*4
n=o>q
if(n)A.d(B.b)
r.push(s.getUint32(o,!0))}for(q=r.length,p=0;p<t;++p){if(!(p<q))return A.a(r,p)
o=r[p]
if(o<=d)if(p>0){n=p-1
if(e){if(!(n<q))return A.a(r,n)
o=o<r[n]}else{if(!(n<q))return A.a(r,n)
o=o<=r[n]}}else o=!1
else o=!0
if(o)throw A.b(B.k8)}m=new A.M(m,s).N(0,(t+1)*4,t*c)
return new A.k0(r,new A.M(m,A.y(m)))},
mD(a,b,c,d){var t,s,r=A.d7(a,b,0,c,d),q=!0
if(r!=null){t=r.a
if(t.length>=2)if(B.a.gY(t)===0){q=t.length
s=q-2
if(!(s>=0))return A.a(t,s)
s=t[s]!==c-1
q=s}}if(q)throw A.b(B.jB)
q=r.a
return B.a.aT(q,0,q.length-1)},
ho(a,b,c,d,e,f,g){var t,s,r=a.R8,q=!0
if(r.length<2e4){t=a.a.e
t===$&&A.f()
if(d>=t)if(e>=d){q=a.R
q===$&&A.f()
q=e>q.length}}if(q)throw A.b(B.jD)
s=a.dF(d,e,b)
B.a.i(r,new A.aZ(b,c,d,e,A.D(s,u.m),a.dI(s),g,f))},
mC(a,b){var t,s=A.d8(a,b?5:4),r=a.a.Q
r===$&&A.f()
t=b?5:4
if(!(t<r.length))return A.a(r,t)
t=new A.kK(s,s+r[t])
B.a.bv(a.to,new A.kI(t))
B.a.bv(a.x1,new A.kJ(t))},
rN(a){var t,s,r,q,p,o=a.R8,n=o.length,m=a.rx,l=m.length,k=a.p2,j=u.S,i=A.bI(k,j),h=a.p1,g=A.bI(h,j)
j=a.d
t=A.bI(j,u._)
try{A.rM(a)}catch(p){if(A.a4(p) instanceof A.c){B.a.aL(o,n,o.length)
B.a.aL(m,l,m.length)
k.W(0)
k.C(0,i)
h.W(0)
h.C(0,g)
s=A.d8(a,2)
o=s
m=a.a.Q
m===$&&A.f()
if(2>=m.length)return A.a(m,2)
m=m[2]
if(typeof o!=="number")return o.I()
r=o+m
q=new A.l1(s,r)
B.a.bv(a.to,new A.l_(q))
B.a.bv(a.x1,new A.l0(q))
j.eg(t)
j.i(0,B.cp)}else throw p}},
rL(a){var t
try{A.rK(a)}catch(t){if(A.a4(t) instanceof A.c){B.a.W(a.to)
a.d.i(0,B.nG)}else throw t}},
ov(a,b){var t,s=a.R8,r=s.length,q=a.ry,p=q.length,o=a.d,n=A.bI(o,u._)
try{A.rP(a,b)}catch(t){if(A.a4(t) instanceof A.c){B.a.aL(s,r,s.length)
B.a.aL(q,p,q.length)
A.mC(a,b)
o.eg(n)
o.i(0,B.cl)}else throw t}},
rQ(a){var t,s,r,q,p,o,n,m,l,k=A.m(u.N,u.S)
for(t=a.R8,s=t.length,r=0;r<t.length;t.length===s||(0,A.w)(t),++r){q=t[r]
k.j(0,q.a,q.c)}p=new A.l2(a)
for(t=a.RG,s=a.p4,o=0;o<t.length;++o){n=t[o]
m=n.b
l=n.c
s.h(0,m)
s.h(0,k.h(0,l))
p.$1(m)
B.a.j(t,o,new A.dv(n.a,m,l,n.d,n.e,n.f))}for(k=a.rx,o=0;o<k.length;++o){n=k[o]
t=n.b
p.$1(t)
B.a.j(k,o,new A.du(n.a,t,n.c,n.d,n.e,n.f,n.r,n.w,n.x,n.y,n.z))}},
ou(a7,a8){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4=a8?3:0,a5=a7.a,a6=a5.Q
a6===$&&A.f()
if(!(a4<a6.length))return A.a(a6,a4)
t=a6[a4]
a6=a8?46:2
a5=a5.e
a5===$&&A.f()
s=A.d7(a7,a6,2,a5,!1)
if(t===0){if(s!=null&&s.a.length-1!==0)throw A.b(B.i7)
return}r=A.mD(a7,a8?47:3,t,!1)
if(s==null||s.a.length-1!==r.length-1)throw A.b(B.fi)
q=A.d8(a7,a4)
for(a6=s.a,p=a7.RG,o=a7.ok,n=a7.p2,m=s.b,l=q+t-1,k=m.a.length-2,j=a7.d,i=a7.R8,h=0;h<a6.length-1;h=d){g=a6[h]
f=r.length
if(!(h<f))return A.a(r,h)
e=q+r[h]
d=h+1
if(!(d<f))return A.a(r,d)
c=q+r[d]
b=!1
if(c>e)if(c===l){f=a7.R
f===$&&A.f()
a=c-1
a0=f.length
if(!(a>=0&&a<a0))return A.a(f,a)
if(f[a]===7){if(!(c>=0&&c<a0))return A.a(f,c)
f=f[c]===13}else f=b
b=f}f=!0
if(g<a5)if(c>e){f=a7.R
f===$&&A.f()
a=c-1
if(!(a>=0&&a<f.length))return A.a(f,a)
f=f[a]!==13&&!b}if(f)throw A.b(B.ie)
f=h*2
a=f>k
if(a)A.d(B.b)
a1=m.b.getUint16(f,!0)!==0
if(a1){f=a7.R
f===$&&A.f()
if(!(g<f.length))return A.a(f,g)
f=f[g]!==2}else f=!1
if(f)throw A.b(B.f4)
a2=(a8?"endnote":"footnote")+"-"+d
o.i(0,g)
n.i(0,g)
f=a7.R
f===$&&A.f()
if(!(e>=0&&e<f.length))return A.a(f,e)
if(f[e]===2){o.i(0,e)
n.i(0,e)}if(a1)f=null
else{if(!(g<f.length))return A.a(f,g)
f=A.L(f[g])}B.a.i(p,new A.dv(d,g,a2,a8,a1,f))
A.ho(a7,a2,a8?B.mj:B.mi,e,c,null,null)
if(b){a3=B.a.gK(i).e
if(a3.length===0||!(B.a.gK(a3) instanceof A.aF)||B.a.gK(a3).b!==c)throw A.b(B.ix)
j.i(0,B.cm)}}},
rO(a0){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a=a0.a.Q
a===$&&A.f()
if(1>=a.length)return A.a(a,1)
t=a[1]
if(t===0)return
s=A.mD(a0,11,t,!0)
a=s.length
r=a0.aW
r===$&&A.f()
if(a-1!==6+r.length*6)throw A.b(B.fl)
q=A.d8(a0,1)
for(a=a0.d,r=a0.R8,p=0;p<s.length-1;p=n){o=q+s[p]
n=p+1
m=q+s[n]
if(o===m)continue
l=a0.R
l===$&&A.f()
k=m-1
j=l.length
if(!(k>=0&&k<j))return A.a(l,k)
if(l[k]!==13)throw A.b(B.j4)
if(p<6){l=B.ov[p]
A.ho(a0,l.b,l,o,k,null,null)
continue}if(k>o){i=k-1
if(!(i>=0))return A.a(l,i)
h=l[i]===7}else h=!1
if(k>o){i=k-1
if(!(i>=0))return A.a(l,i)
l=l[i]!==13&&!h}else l=!0
if(l)throw A.b(B.f0)
l=p-6
g=B.c.D(l,6)
f=B.c.L(l,6)
e=f===0||f===1||f===4
if(f<4)d=(f&1)===0?B.lT:B.bC
else d=B.bD
c=e?B.M:B.aG
A.ho(a0,c.b+"-"+g+"-"+d.b,c,o,k,d,g)
if(h){b=B.a.gK(r).e
if(b.length===0||!(B.a.gK(b) instanceof A.aF)||B.a.gK(b).b!==k)throw A.b(B.dr)
a.i(0,B.cm)}}},
rM(c9){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8,b9,c0,c1,c2,c3,c4,c5,c6=null,c7=c9.a,c8=c7.Q
c8===$&&A.f()
if(2>=c8.length)return A.a(c8,2)
t=c8[2]
c8=c7.e
c8===$&&A.f()
s=A.d7(c9,4,30,c8,!1)
if(t===0){if(s!=null&&s.a.length-1!==0)throw A.b(B.k7)
return}r=A.mD(c9,5,t,!1)
if(s==null||s.a.length-1!==r.length-1)throw A.b(B.fB)
q=A.h([],u.s)
p=c7.a6(36)
o=c7.c
o===$&&A.f()
n=o.N(0,p.a,p.b)
m=A.y(n)
l=new A.M(n,m)
for(n=n.length,k=n-2,j=0;j<n;){if(j>=0)i=j>k
else i=!0
if(i)A.d(B.b)
h=m.getUint16(j,!0)
j+=2
if(h>=56||q.length>=32767)throw A.b(B.hQ)
B.a.i(q,A.l3(c9,l,j,h))
j+=h*2}g=A.rI(c9)
f=c7.a6(112)
e=f.a
d=f.b
if(d!==0){c7=s.a
if(d!==(c7.length-1)*18)throw A.b(B.eK)
o=o.N(0,e,d)
n=A.y(o)
c=new A.M(o,n)
b=A.h([],u.t)
for(o=o.length-4,a=0;a<c7.length-1;++a){m=a*18
k=m+6
i=k>o
if(i)A.d(B.b)
a0=n.getUint32(k,!0)
m+=10
k=m>o
if(k)A.d(B.b)
a1=n.getInt32(m,!0)
m=!0
if(a0<=64){k=b.length
if(a0<=k){i=a0===0
if(!(i&&a1!==0))if(!i){if(a1<0){i=a+a1
a2=a0-1
if(!(a2>=0&&a2<k))return A.a(b,a2)
if(i===b[a2]){m=i*18+6
if(m>=0)k=m>o
else k=!0
if(k)A.d(B.b)
m=n.getUint32(m,!0)+1!==a0}}}else m=!1}}if(m)throw A.b(B.dR)
B.a.sl(b,a0)
B.a.i(b,a)}}else c=c6
a3=A.d8(c9,2)
for(c7=s.a,o=c==null,n=!o,m=s.b,k=c9.p1,i=u.t,a2=c9.p2,a4=c9.rx,a5=m.a.length,a6=a5-2,a5-=4,a=0;a<c7.length-1;a=b0){a7=c7[a]
a8=r.length
if(!(a<a8))return A.a(r,a)
a9=a3+r[a]
b0=a+1
if(!(b0<a8))return A.a(r,b0)
b1=a3+r[b0]
a8=!0
if(a7<c8){b2=c9.R
b2===$&&A.f()
b3=b2.length
if(!(a7<b3))return A.a(b2,a7)
if(b2[a7]===5)if(a9<b1){if(!(a9>=0&&a9<b3))return A.a(b2,a9)
if(b2[a9]===5){a8=b1-1
if(!(a8>=0&&a8<b3))return A.a(b2,a8)
a8=b2[a8]!==13}}}if(a8)throw A.b(B.ex)
b4=a*30
a8=b4>a6
if(a8)A.d(B.b)
a8=m.b
b5=a8.getUint16(b4,!0)
if(b5>9)throw A.b(B.jo)
b2=b4+20
b3=b2>a6
if(b3)A.d(B.b)
b6=a8.getUint16(b2,!0)
if(b6>=q.length)throw A.b(B.hI)
b2=b4+26
b3=b2>a5
if(b3)A.d(B.b)
b7=a8.getInt32(b2,!0)
b8=g.h(0,b7)
if(b7!==-1&&b8==null)throw A.b(B.fh)
b9="comment-"+a
k.C(0,A.h([a7,a9],i))
a2.i(0,a7)
a8=b8==null
b2=a8?c6:b8.a
a8=a8?c6:b8.b
if(!(b6<q.length))return A.a(q,b6)
b3=q[b6]
c0=A.l3(c9,m,b4+2,b5)
if(o)c1=c6
else{c1=a*18
c2=c1>c.a.length-4
if(c2)A.d(B.b)
c1=A.oU(c.b.getUint32(c1,!0))}if(n){c2=a*18+6
c3=c2>c.a.length-4
if(c3)A.d(B.b)
c2=c.b.getUint32(c2,!0)===0}else c2=!0
if(c2)c2=c6
else{c2=a*18+10
c3=c2>c.a.length-4
if(c3)A.d(B.b)
c2=a+c.b.getInt32(c2,!0)}if(n){c3=a*18+14
c4=c3>c.a.length-4
if(c4)A.d(B.b)
c3=(c.b.getUint32(c3,!0)&2)!==0}else c3=!1
if(o)c4=c6
else{c4=a*18
c5=c4>c.a.length-18
if(c5)A.d(B.b)
c5=A.B(c.a,c4,c4+18)
B.f.a0(new Uint8Array(A.a0(c5)))
c4=new A.i8(e+c4)
if(c5.length!==18)A.d(B.f3)}B.a.i(a4,new A.du(a,a7,b9,b2,a8,b3,c0,c1,c2,c3,c4))
A.ho(c9,b9,B.mk,a9,b1,c6,c6)}},
rP(b0,b1){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7=b1?5:4,a8=b0.a,a9=a8.Q
a9===$&&A.f()
t=b1?5:4
if(!(t<a9.length))return A.a(a9,t)
s=a9[t]
if(s===0)return
r=A.d7(b0,b1?58:56,22,s,!1)
t=!0
if(r!=null){q=r.a
if(q.length-1>=1)if(B.a.gY(q)===0){t=B.a.gK(q)
p=q.length
o=p-1-1
if(!(o>=0))return A.a(q,o)
o=t<=q[o]
t=o}}if(t)throw A.b(B.b9)
t=r.a
if(B.a.gK(t)>s){q=t.length
p=q-1
o=!0
if(p>=2){--p
if(!(p>=0))return A.a(t,p)
if(t[p]===s-1){q=B.a.gK(t)
p=a8.f
p===$&&A.f()
p=q!==p+1
q=p}else q=o}else q=o
if(q)throw A.b(B.b9)
b0.d.i(0,B.nx)}if(b1){if(1>=a9.length)return A.a(a9,1)
n=a9[1]}else{a8=a8.e
a8===$&&A.f()
n=a8}m=b1?A.d8(b0,1):0
l=A.d7(b0,b1?41:40,26,n,!1)
a8=u.S
k=A.m(a8,a8)
j=A.z(a8)
if(l!=null)for(a9=l.a,q=l.b,p=q.a.length-4,i=0;i<a9.length-1;++i){o=i*26
h=o>p
if(h)A.d(B.b)
g=q.b.getUint32(o,!0)
if(k.v(g)){if(!b1||!j.i(0,g))throw A.b(B.ar)
continue}if(!(i<a9.length))return A.a(a9,i)
k.j(0,g,m+a9[i])}f=A.d8(b0,a7)
e=A.z(a8)
d=A.z(a8)
for(a8=b0.ry,a9=r.b,q=a9.a.length,p=q-2,q-=4,o=b0.d,h=!b1,i=0;i<t.length-1-1;i=b){c=f+t[i]
b=i+1
a=f+t[b]
a0=i*22
a1=a0+8
a2=a1>p
if(a2)A.d(B.b)
a2=a9.b
a3=a2.getUint16(a1,!0)
if(a3!==0){if((a3&1)===0||a-c!==1)throw A.b(B.dw)
continue}if(a-c>=2){a1=b0.R
a1===$&&A.f()
a4=a-1
if(!(a4>=0&&a4<a1.length))return A.a(a1,a4)
a4=a1[a4]!==13
a1=a4}else a1=!0
if(a1)throw A.b(B.jA)
a1=a0+14
a4=a1>q
if(a4)A.d(B.b)
g=a2.getUint32(a1,!0)
a1=a0>q
if(a1)A.d(B.b)
a5=a2.getUint32(a0,!0)
if(a5===0||a5>4096)throw A.b(B.b2)
if(!k.v(g)){if(!h||a5!==1||g===0||!d.i(0,g))throw A.b(B.b2)
o.i(0,B.nD)}if(j.q(0,g))a0=a5!==1||!e.i(0,g)
else a0=!1
if(a0)throw A.b(B.ar)
if(a5>1)o.i(0,B.i)
a6=(b1?"header-textbox":"textbox")+"-"+b
B.a.i(a8,new A.ce(b,a6,b1,k.h(0,g),g,a5,null))
a0=b1?B.aH:B.bV
A.ho(b0,a6,a0,c,a-1,null,null)}if(e.a!==j.a)throw A.b(B.ar)},
rJ(c7,c8){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8,b9,c0,c1,c2=null,c3=u.w,c4=u.S,c5=A.m(c3,c4),c6=A.m(c3,u.bN)
for(t=c7.ry,s=0;s<t.length;++s){r=t[s]
c5.j(0,new A.v(r.c,r.a),s)}q=A.z(u.n4)
p=A.z(c3)
o=A.z(c3)
n=A.z(c3)
for(c3=c8.c,m=c3.length,l=0;l<m;++l){k=c3[l]
j=k.c
i=k.a
h=new A.v(j,i)
if(!p.i(0,h))if(!j||!o.i(0,h))throw A.b(B.T)
g=k.ch
if(g==null||g===0)continue
f=g&65535
e=new A.v(j,B.c.T(g,16))
if(c5.h(0,e)==null||f>=4096||!q.i(0,new A.az(j,i,k.b)))throw A.b(B.T)
J.aW(c6.am(e,new A.kL()),new A.aM(i,k.b,f,k.CW))}c3=c7.R8
m=A.N(c3)
j=m.k("a3<1>")
d=A.a6(new A.a3(c3,m.k("o(1)").a(new A.kM()),j),j.k("l.E"))
B.a.ac(d,new A.kN())
c=new A.kZ(d)
for(m=new A.a9(c6,c6.$ti.k("a9<1,2>")).gE(0),j=u.g,i=c7.x1,b=c7.to,a=c7.RG,a0=c7.rx,a1=c7.d,a2=u.N,a3=A.N(i),a4=a3.k("o(1)"),a3=a3.k("cU<1>"),a5=u.t,a6=c2;m.t();){a7=m.d
a8=c5.h(0,a7.a)
a8.toString
if(!(a8<t.length))return A.a(t,a8)
r=t[a8]
a9=a7.b
b0=J.bf(a9)
b0.ac(a9,new A.kR())
if(b0.gl(a9)===2&&b0.ae(a9,new A.kS())){if(a6==null)a6=A.nV(b,a0,i,c8,a,c3)
b1=a6.hJ(r,a9)
if(b1!=null){b0=b1.a
b2=A.ae([b0],!1,j)
b2.$flags=3
b3=b1.b
b2=A.ae([b3],!1,j)
b2.$flags=3
b2=A.ae([b3],!1,j)
b2.$flags=3
B.a.j(t,a8,new A.ce(r.a,r.b,!0,r.d,r.e,1,c2))
a1.i(0,B.ny)
a1.i(0,B.cn)
a8=b0.a
if(a8===b3.a){n.i(0,new A.v(!0,a8))
a1.i(0,B.nz)}a1.i(0,B.i)
continue}}if(b0.J(a9,new A.kT(o,r)))throw A.b(B.T)
if(b0.gl(a9)>4096||b0.gY(a9).c!==0)throw A.b(B.am)
b3=r.c
if(b3&&r.r===1&&b0.gl(a9)>1&&b0.ae(a9,new A.kU())){if(a6==null)a6=A.nV(b,a0,i,c8,a,c3)
b4=B.a.cF(c3,new A.kV(r))
b3=A.z(c4)
for(b5=a4.a(new A.kW(r)),b6=B.a.gE(i),b5=new A.cU(b6,b5,a3);b5.t();){b7=b6.gA()
b8=A.h([b7.c,b7.d-1],a5)
b7=b7.e
if(b7!=null)b8.push(b7)
b3.C(0,b8)}if(A.ns(b4.d-b4.c,new A.kX(b4),c4).J(0,new A.kY(c7,b3))||!a6.hP(r,a9))throw A.b(B.bd)
b3=b0.cR(a9,new A.kO(r))
b9=A.a6(b3,b3.$ti.k("l.E"))
if(b9.length!==1||b0.J(a9,new A.kP(c,A.z(a2))))throw A.b(B.bd)
b2=A.ae(b9,!1,j)
b2.$flags=3
b2=A.ae(b0.cR(a9,new A.kQ(r)),!1,j)
b2.$flags=3
B.a.j(t,a8,new A.ce(r.a,r.b,!0,r.d,r.e,1,c2))
a1.i(0,B.cn)
continue}b5=r.e
if(b0.gY(a9).a!==b5)throw A.b(B.e_)
b6=r.r
c0=b6===1&&b0.gl(a9)>1
if(b0.gl(a9)!==b6&&!c0)throw A.b(B.am)
for(s=0;s<b0.gl(a9);++s){if(b0.h(a9,s).c!==s)throw A.b(B.am)
c1=b0.h(a9,s).d
if(c0){b7=s+1
b7=b7<b0.gl(a9)&&c1!==b0.h(a9,b7).a}else b7=!1
if(b7)throw A.b(B.eJ)
if(c1==null||c1===0)continue
b7=s+1
if(b7>=b0.gl(a9)||c1!==b0.h(a9,b7).a)throw A.b(B.iZ)}if(c0){a1.i(0,B.nv)
a1.i(0,B.i)}b0=b0.gl(a9)
b6=c0?b6:c2
b2=A.ae(a9,!1,j)
b2.$flags=3
B.a.j(t,a8,new A.ce(r.a,r.b,b3,r.d,b5,b0,b6))}if(o.a!==n.a)throw A.b(B.T)},
l3(a,b,c,d){var t,s,r,q,p,o
b.m(c,d*2)
t=A.h([],u.t)
for(s=b.b,r=b.a.length-2,q=0;q<d;++q){p=c+2*q
o=p>r
if(o)A.d(B.b)
t.push(s.getUint16(p,!0))}A.dc(t)
return A.ai(t,0,null)},
ot(a,b,c,d){var t,s,r,q,p,o,n,m,l,k,j,i,h=A.d7(a,b,4,d,!0),g=A.d7(a,c,0,d,!0),f=h==null
if(f&&g==null)return B.ob
if(f||g==null||h.a.length-1!==g.a.length-1)throw A.b(B.ke)
t=A.z(u.S)
s=A.h([],u.mO)
for(f=h.a,r=h.b,q=g.a,p=r.a.length-2,o=0;o<f.length-1;++o){n=o*4
m=n>p
if(m)A.d(B.b)
m=r.b
l=m.getUint16(n,!0)
if(l>=q.length-1||!t.i(0,l))throw A.b(B.eg)
if(!(o<f.length))return A.a(f,o)
k=f[o]
if(!(l<q.length))return A.a(q,l)
j=q[l]
if(j<k)throw A.b(B.fV)
n+=2
i=n>p
if(i)A.d(B.b)
B.a.i(s,new A.az(k,j,m.getUint16(n,!0)))}return s},
rK(a){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e=a.R
e===$&&A.f()
t=A.ot(a,22,23,e.length)
e=a.a
s=e.a6(21)
r=s.b
if(r===0){if(t.length!==0)throw A.b(B.hu)
return}e=e.c
e===$&&A.f()
e=e.N(0,s.a,r)
q=A.y(e)
p=new A.M(e,q)
o=!0
if(p.n(0)===65535)if(p.n(4)===0){o=p.n(2)
n=t.length
o=o!==n||n>16380}if(o)throw A.b(B.eR)
m=A.z(u.N)
for(o=t.length,n=a.to,e=e.length-2,l=6,k=0;k<t.length;t.length===o||(0,A.w)(t),++k,l=f){j=t[k]
i=j.c
if(l>=0)h=l>e
else h=!0
if(h)A.d(B.b)
g=q.getUint16(l,!0)
l+=2
if(g===0||g>40)throw A.b(B.eI)
f=l+g*2
if(!m.i(0,A.l3(a,p,l,g)))throw A.b(B.hs)
h=B.c.T(i,8)
if((i&32768)!==0&&(i&127)>=(h&63))throw A.b(B.fz)
B.a.i(n,new A.cy(j.a,j.b))}if(l!==r)throw A.b(B.it)},
rR(a){var t,s,r,q,p,o,n,m,l,k,j,i=A.a6(a.R8,u.C)
B.a.ac(i,new A.l4())
for(t=a.to,s=t.length,r=i.length,q=a.a.e,p=0;p<s;++p){o=t[p]
n=o.c
q===$&&A.f()
if(n<=q)continue
for(m=o.b,l=r,k=0;k<l;){j=B.c.D(k+l,2)
if(!(j<r))return A.a(i,j)
if(i[j].c<=m)k=j+1
else l=j}if(k!==0){m=k-1
if(!(m>=0&&m<r))return A.a(i,m)
m=n>i[m].d
n=m}else n=!0
if(n)throw A.b(B.he)}},
rI(a){var t,s,r,q,p,o,n,m,l,k,j,i=a.a,h=i.e
h===$&&A.f()
t=A.ot(a,42,43,h)
s=i.a6(37)
r=s.b
if(r===0){if(t.length!==0)throw A.b(B.j5)
return B.oL}i=i.c
i===$&&A.f()
i=i.N(0,s.a,r)
h=A.y(i)
q=new A.M(i,h)
p=!0
if(q.n(0)===65535)if(q.n(4)===10){p=q.n(2)
o=t.length
p=p!==o||r!==6+o*12}if(p)throw A.b(B.iF)
n=A.m(u.S,u.k)
for(i=i.length,p=i-2,i-=4,m=0;m<t.length;++m){l=6+m*12
o=l>p
if(o)A.d(B.b)
if(h.getUint16(l,!0)===0){o=l+2
k=o>p
if(k)A.d(B.b)
o=h.getUint16(o,!0)!==256}else o=!0
if(o)throw A.b(B.iG)
o=l+4
k=o>i
if(k)A.d(B.b)
j=h.getInt32(o,!0)
if(n.v(j))throw A.b(B.fy)
if(!(m<t.length))return A.a(t,m)
o=t[m]
n.j(0,j,new A.v(o.a,o.b))}return n},
dc(a){var t,s,r,q
for(t=a.length,s=0;s<t;++s){r=a[s]
if(r>=55296&&r<=56319){++s
if(s<t){if(!(s<t))return A.a(a,s)
q=a[s]
q=q<56320||q>57343}else q=!0
if(q)throw A.b(B.S)}else if(r>=56320&&r<=57343)throw A.b(B.S)}},
oU(a){var t,s,r,q,p,o
if(a==null||a===0)return null
t=a&63
s=B.c.T(a,6)&31
r=B.c.T(a,11)&31
q=B.c.T(a,16)&15
p=B.c.T(a,20)
if(t>59||s>23||r<1||q<1||q>12)return null
o=A.qa(1900+(p&511),q,r,s,t)
return A.nL(o)===r&&A.nM(o)===q?o:null},
lM(a,b,c,d){var t,s,r=a.a
if((r>>>10&7)===b)t=c&&B.pF.q(0,r)
else t=!0
if(t)throw A.b(B.ja)
switch(b){case 1:t=B.p6
break
case 2:t=B.pB
break
default:t=B.py
break}if(t.q(0,r))throw A.b(B.k2)
if(r===62999){t=!0
if(!c)if(d===11){t=a.b
t.m(0,1)
s=t.a
if(0>=s.length)return A.a(s,0)
t=s[0]!==3||t.n(1)!==0}}else t=!1
if(t)throw A.b(B.iv)},
tU(a){var t
for(t=0;t<7;++t)a.Z(0,B.ox[t])},
hs(a,b){var t,s,r,q,p
a.m(0,1)
t=a.a
s=t.length
if(0>=s)return A.a(t,0)
r=t[0]
a.m(1,1)
if(1>=s)return A.a(t,1)
q=t[1]
t=u.q.a(b.h(0,"tableDefinition"))
p=t==null?null:t.b.length
if(p==null)p=0
if(r>=q||q>p)throw A.b(B.iP)
return new A.v(r,q)},
oZ(a,b,c){var t,s=!0
if(a<=3)if(!(c&&b<0))if(!(a===1&&!c&&b!==0)){if(a===2)t=b<0||b>5000
else t=!1
if(!t)if(a===3)s=b<0||b>31680
else s=!1}if(s)throw A.b(B.ig)
if(!(a<4))return A.a(B.cG,a)
s=B.cG[a]
return new A.iJ(s)},
oD(a,b,c,d){var t,s,r,q="tableDefinition",p=u.iS.a(a.h(0,q)),o=p.b,n=A.h([],u.h)
for(t=p.c,s=0;s<o.length;++s){r=s<t.length?t[s]:B.x
n.push(A.bC(r,s>=b&&s<c?d:B.x))}a.j(0,q,new A.bX(p.a,o,n))},
ta(a2,a3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a="tableDefinition",a0="tableOrigin",a1=u.q.a(a3.h(0,a))
if(a1==null){t=A.t(a3.h(0,a0))
a1=new A.bX(A.h([t==null?0:t],u.t),B.aa,B.oa)}t=u.t
s=A.h([],t)
for(r=a1.b,q=a1.a,p=0;p<r.length;p=o){o=p+1
n=q.length
if(!(o<n))return A.a(q,o)
m=q[o]
if(!(p<n))return A.a(q,p)
s.push(m-q[p])}n=u.S
m=A.a6(r,n)
l=A.h([],u.h)
for(k=a1.c,p=0;p<m.length;++p)l.push(p<k.length?k[p]:B.x)
j=a2.b
k=a2.a
if(k===30241){j.m(0,1)
k=j.a
i=k.length
if(0>=i)return A.a(k,0)
h=k[0]
j.m(1,1)
if(1>=i)return A.a(k,1)
g=k[1]
f=j.F(2)
k=m.length
if(h>k||g===0||g+k>63||f<0)throw A.b(B.iU)
B.a.cG(s,h,A.bJ(g,f,!1,n))
B.a.cG(m,h,A.bJ(g,0,!1,n))
B.a.cG(l,h,A.bJ(g,B.x,!1,u.nm))
A.oX(a3,h,0,g,r.length)}else{e=A.hs(j,a3)
h=e.a
d=e.b
if(k===22050){n=d-h
if(n===m.length)throw A.b(B.eB)
B.a.aL(s,h,d)
B.a.aL(m,h,d)
B.a.aL(l,h,d)
A.oX(a3,h,n,0,r.length)}else if(k===30243){f=j.F(2)
if(f<0)throw A.b(B.dG)
for(p=h;p<d;++p)B.a.j(s,p,f)}else for(r=k===22053,p=h;p<d;++p){if(!(p<m.length))return A.a(m,p)
n=m[p]
if(r)k=0
else k=p===h?2:1
B.a.j(m,p,(n&4294967292|k)>>>0)}}c=A.h([B.a.gY(q)],t)
for(t=s.length,b=0;b<s.length;s.length===t||(0,A.w)(s),++b){f=s[b]
B.a.i(c,B.a.gK(c)+f)}if(B.a.gK(c)-B.a.gY(c)>31680||B.a.J(c,new A.lp()))throw A.b(B.fd)
a3.j(0,a,new A.bX(c,m,l))
a3.am(a0,new A.lq(c))},
oX(a,b,c,d,e){var t=new A.lJ(a,e,b,c,d),s=u.jn
t.$1$1("cellShading",s)
t.$1$1("cellShadingRaw",s)
t.$1$1("cellAlignment",u.S)
t.$1$1("cellMargins",u.c_)},
tV(a,b){var t,s,r="tableStyleId",q="tableGroup",p="tableRtl",o="tableRtl90",n=!0
if(J.k(a.h(0,r),b.h(0,r)))if(J.k(a.h(0,q),b.h(0,q))){n=J.k(a.h(0,p),!0)||J.k(a.h(0,o),!0)
n=n!==(J.k(b.h(0,p),!0)||J.k(b.h(0,o),!0))}if(n)return!1
for(t=0;t<8;++t){n="tablePosition"+B.nS[t]
s=a.h(0,n)
if(s==null)s=0
n=b.h(0,n)
if(!J.k(s,n==null?0:n))return!1}return!0},
oY(a){var t,s,r=A.t(a.h(0,"tableAlignment"))
if(r!=null){if(r>>>0!==r||r>=5)return A.a(B.Q,r)
return B.Q[r]}t=A.t(a.h(0,"tablePhysicalAlignment"))
if(t==null)return B.L
s=J.k(a.h(0,"tableRtl"),!0)||J.k(a.h(0,"tableRtl90"),!0)?2-t:t
if(!(s>=0&&s<5))return A.a(B.Q,s)
return B.Q[s]},
u7(a,b){var t,s,r,q="tableRevisionUnsupportedOperations",p=a.a
if((p>>>10&7)!==5||b.h(0,"tableRevisionSnapshot")==null||B.pl.q(0,p))return
t=u.S
s=A.z(t)
r=u.lH.a(b.h(0,q))
if(r!=null)s.C(0,r)
s.i(0,p)
b.j(0,q,A.ex(s,t))},
rT(a,b){var t,s,r,q
if(!B.a.J(b,new A.l6()))return!1
t=A.z(u.S)
for(s=b.length,r=0;r<b.length;b.length===s||(0,A.w)(b),++r){q=b[r].f
if(q!=null)t.i(0,q)}return t.J(0,new A.l7(a))},
rS(a,b,c){var t=b.d,s=t==null,r=s?null:t.a,q=!0
if(c)if(!s)if(r!=null){s=r.c
q=b.c
s=s===(q==null?b.b:q)}else s=q
else s=q
else s=q
if(s)return t
a.d.i(0,B.o)
return new A.fF(r,t.b,t.c,t.d,A.D(t.f,u.S))},
rU(a,b){var t,s,r,q=null,p=u.jw.a(b.h(0,"tableRevisionSnapshot")),o=J.k(b.h(0,"tableRevisionMarked"),!0),n=p==null
if(n&&!o)return q
t=A.h([],u.t)
s=u.lH.a(b.h(0,"tableRevisionUnsupportedOperations"))
if(s!=null)B.a.C(t,s)
B.a.bz(t)
r=(n?q:p.b)===!0
if(!o||!r||t.length!==0)a.d.i(0,B.o)
n=n?q:p.a
s=o?A.bY(a,b,"tableRevision",q):B.bU
return new A.fF(n,s,o,r,A.D(t,u.S))},
ox(a,b){var t
if(b==null)return null
t=a.aP
if(t.v(b))return b
if(t.v(11))return 11
a.d.i(0,B.i)
return null},
rW(a,b){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d=A.rT(a,b),c=A.h([],u.aB)
for(t=u.r,s=u.d,r=u.I,q=u.z,p=0;p<b.length;++p){o=b[p]
n=A.rS(a,o,d)
if(!(p<b.length))return A.a(b,p)
m=b[p]
l=m.f
k=A.m(q,q)
if(l!=null)for(j=A.f3(a,l),i=j.length,h=0;h<j.length;j.length===i||(0,A.w)(j),++h)k.C(0,j[h].f.x)
if(!(p<b.length))return A.a(b,p)
k.C(0,b[p].at)
k=A.V(k,s,r)
if(!(p<b.length))return A.a(b,p)
j=b[p]
i=[]
g=0
for(;;){if(!(p<b.length))return A.a(b,p)
f=b[p]
if(!(g<f.a.length))break
i.push(A.rX(a,f,p,b,g));++g}e=A.ae(i,!1,t)
e.$flags=3
c.push(new A.aU(e,o.b,o.c,n,m.e,l,m.r,m.w,m.x,m.y,j.z,j.Q,m.as,k))}return c},
rX(a,b,c,d,e){var t,s,r,q,p,o,n,m=null,l=b.a
if(!(e<l.length))return A.a(l,e)
t=l[e]
s=A.rY(a,b,c,d,e)
l=t.x
r=A.bC(A.bC(B.my,s),l)
q=u.z
q=A.m(q,q)
for(p=s.b.gaO(),p=p.gE(p),l=l.b;p.t();){o=p.gA()
n=o.a
if(l.h(0,n)==null||l.h(0,n).a==="none")q.j(0,n,o.b)}r=A.bC(A.bC(r,new A.aw(m,A.V(q,u.J,u.e),m,m,m,m,m,m,B.y)),new A.aw(t.geu(),B.E,m,m,m,m,m,m,B.y))
return new A.br(t.a,t.ghk(),t.c,t.d,t.e,t.f,t.r,r.a,r)},
rV(b6){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5=null
for(t=b6.y,t=new A.a9(t,A.u(t).k("a9<1,2>")).gE(0),s=u.hC,r=u.kK,q=u.nm,p=u.z,o=b6.aP,n=b6.c,m=b6.al,l=u.G;t.t();){k=t.d
j=k.b
if(j.d!==3)continue
i=A.rZ(b6,j)
h=k.a
m.j(0,h,i)
g=A.m(s,q)
f=A.h([],l)
for(e=j.r,d=e.length,c=b5,b=c,a=0;a<e.length;e.length===d||(0,A.w)(e),++a){a0=e[a]
A.lM(a0,5,!1,h)
a1=a0.b
a2=a0.a
if(a2===54890){a2=a1.a
a3=a2.length
if(a3<2)throw A.b(B.jm)
a4=a1.b.getUint16(0,!0)
if(a4===0||a4>2048||(a4&a4-1)!==0)throw A.b(B.hM)
a5=B.c.gbN(a4)-1
if(!(a5>=0&&a5<12))return A.a(B.a8,a5)
a6=B.a8[a5]
a5=a3-2
a3=2>a3-a5
if(a3)A.d(B.b)
a7=A.f6(A.B(a2,2,2+a5),n,b5,!1)
for(a2=a7.length,a8=0;a8<a7.length;a7.length===a2||(0,A.w)(a7),++a8)A.lM(a7[a8],5,!0,b5)
a2=g.h(0,a6)
if(a2==null)a2=B.x
g.j(0,a6,A.bC(a2,A.ow(b6,a7,!0)))}else{a3=a2===13448
if(a3||a2===13449){a2=0>a1.a.length-1
if(a2)A.d(B.b)
a2=a1.a
if(0>=a2.length)return A.a(a2,0)
a9=a2[0]
if(a9<1||a9>3)throw A.b(B.jC)
if(a3)b=a9
else c=a9}else B.a.i(f,a0)}}j=j.c
if(j===4095)j=b5
e=A.ow(b6,f,!1)
d=A.V(g,s,q)
A.oA(b6,i.a,i.b)
a2=A.m(p,p)
for(a3=i.c,a5=A.iN(s),a5.C(0,new A.I(a3,A.u(a3).k("I<1>"))),b0=i.d,a5.C(0,new A.I(b0,A.u(b0).k("I<1>"))),b1=A.u(a5),b2=new A.bT(a5,a5.r,b1.k("bT<1>")),b2.c=a5.e,b1=b1.c;b2.t();){a5=b2.d
if(a5==null)a5=b1.a(a5)
b3=a3.h(0,a5)
if(b3==null)b3=B.n
b4=b0.h(0,a5)
a2.j(0,a5,A.oA(b6,b3,b4==null?B.n:b4))}o.j(0,h,new A.ca(h,j,b,c,e,d,A.V(a2,s,r)))}for(t=new A.cM(o,o.r,o.e,A.u(o).k("cM<1>"));t.t();)A.f3(b6,t.d)},
f3(a,b){var t,s,r,q=A.h([],u.gc),p=A.z(u.S)
for(t=a.aP,s=b;s!=null;){r=t.h(0,s)
if(r==null||!p.i(0,s)||q.length>=64)throw A.b(B.jO)
B.a.i(q,r)
s=r.c}t=u.li
t=A.a6(new A.cQ(q,t),t.k("W.E"))
return t},
ow(a1,a2,a3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f=null,e=u.d,d=u.I,c=A.m(e,d),b=u.J,a=u.e,a0=A.m(b,a)
for(t=a2.length,s=a1.d,r=a1.c,q=f,p=q,o=p,n=0;n<a2.length;a2.length===t||(0,A.w)(a2),++n){m=a2[n]
if(++r.b>2e6)A.d(B.u)
l=m.b
k=m.a
if(22074===k)continue
if(54919===k){o=A.mM(l,s,!1)
continue}if(13436===k){j=0>l.a.length-1
if(j)A.d(B.b)
j=l.a
if(0>=j.length)return A.a(j,0)
i=j[0]
if(i>2)throw A.b(B.bb)
p=B.a9[i]
continue}if(13437===k){j=0>l.a.length-1
if(j)A.d(B.b)
j=l.a
if(0>=j.length)return A.a(j,0)
h=j[0]
if(h>1)A.d(B.l)
q=h!==0
continue}if(54846===k||54836===k){c.C(0,A.oT(l,k===54846,!0).c)
continue}if(54789===k||54803===k){a0.C(0,A.oS(l,k===54789))
continue}if(54399!==k)j=k>=54912&&k<=54918
else j=!0
if(j){if(!a3)throw A.b(B.e9)
switch(k){case 54399:j=B.a0
break
case 54912:j=B.a2
break
case 54913:j=B.a1
break
case 54914:j=B.a3
break
case 54915:j=B.a4
break
case 54916:j=B.a5
break
case 54917:j=B.c_
break
default:j=B.c0
break}g=A.lC(l,!1)
if(g!=null)a0.j(0,j,g)
a3=!0
continue}s.i(0,B.i)}return new A.aw(o,A.V(a0,b,a),p,q,f,f,f,f,A.V(c,e,d))},
rY(a1,a2,a3,a4,a5){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c=null,b=a2.f,a=b==null,a0=a?A.h([],u.gc):A.f3(a1,b)
for(t=a0.length,s=B.x,r=0;r<a0.length;a0.length===t||(0,A.w)(a0),++r)s=A.bC(s,a0[r].f)
q=a?A.h([],u.f8):A.oy(a1,a2,a3,a4,a5)
a=u.J
t=u.e
p=A.aN(s.b,a,t)
p.C(0,a2.as)
o=A.m(a,t)
n=p.h(0,a3===0?B.a0:B.a4)
if(n!=null)o.j(0,B.a0,n)
m=p.h(0,a3===a4.length-1?B.a2:B.a4)
if(m!=null)o.j(0,B.a2,m)
l=p.h(0,a5===0?B.a1:B.a5)
if(l!=null)o.j(0,B.a1,l)
k=p.h(0,a5===a2.a.length-1?B.a3:B.a5)
if(k!=null)o.j(0,B.a3,k)
s=new A.aw(s.a,A.V(o,a,t),s.c,s.d,s.e,s.f,s.r,s.w,s.x)
for(p=q.length,r=0;r<q.length;q.length===p||(0,A.w)(q),++r){j=q[r]
for(i=a0.length,h=0;h<a0.length;a0.length===i||(0,A.w)(a0),++h){g=a0[h].r.h(0,j)
if(g!=null)s=A.bC(s,g)}}p=u.z
p=A.m(p,p)
for(o=new A.a9(o,o.$ti.k("a9<1,2>")).gE(0),i=s.b;o.t();){f=o.d
e=f.a
d=i.h(0,e)
if((d==null?c:d.a)==="none")p.j(0,e,f.b)}return A.bC(s,new A.aw(c,A.V(p,a,t),c,c,c,c,c,c,B.y))},
oy(a,b,c,d,e){var t,s,r,q,p,o,n,m,l,k,j,i,h,g=b.r,f=b.f
f.toString
f=A.f3(a,f)
t=f.length
s=1
r=1
q=0
for(;q<t;++q){p=f[q]
o=p.d
s=o==null?s:o
n=p.e
r=n==null?r:n}f=(g&32)===0
if(!f)m=c===0||b.b
else m=!1
l=(g&64)!==0&&c===d.length-1&&!m
t=(g&128)!==0
k=t&&e===0
j=(g&256)!==0&&e===b.a.length-1&&!k
if(f)i=0
else{f=A.qe(A.bw(d,0,A.lP(c,"count",u.S),A.N(d).c),0,u.f)
h=A.u(f)
i=new A.a3(f,h.k("o(l.E)").a(new A.l8()),h.k("a3<l.E>")).gl(0)}f=A.h([],u.f8)
if(!m&&!l&&(g&512)===0)f.push((B.c.V(c-i,s)&1)===0?B.c9:B.ca)
if(!k&&!j&&(g&1024)===0)f.push((B.c.V(e-(t?1:0),r)&1)===0?B.c7:B.c8)
if(k)f.push(B.c5)
if(j)f.push(B.c6)
if(m)f.push(B.c1)
if(l)f.push(B.c2)
t=c===0
if(t&&m&&k)f.push(B.cc)
if(t&&m&&j)f.push(B.cb)
if(c===d.length-1&&l&&k)f.push(B.c4)
if(c===d.length-1&&l&&j)f.push(B.c3)
return f},
oS(a,b){var t,s,r,q,p,o,n,m=b?4:8,l=a.a,k=l.length
if(k!==m*6)throw A.b(B.eM)
t=u.J
s=u.e
r=A.m(t,s)
for(k-=m,q=0;q<6;++q){p=q*m
o=p>k
if(o)A.d(B.b)
p=A.B(l,p,p+m)
n=A.lC(new A.M(p,A.y(p)),b)
if(n!=null)r.j(0,B.aP[q],n)}return A.V(r,t,s)},
lC(a,b){var t
if(!(b&&a.p(0)===4294967295))t=!b&&a.p(4)===4294967295
else t=!0
if(t)return B.kr
return A.oR(a,b)},
bC(a,b){var t,s,r,q,p,o,n,m=b.a,l=m==null
if((l?null:m.a)==="nil"){l=a.a
m=l==null?m:l}else if(l)m=a.a
l=u.z
t=A.aN(a.b,l,l)
t.C(0,b.b)
t=A.V(t,u.J,u.e)
s=b.c
if(s==null)s=a.c
r=b.d
if(r==null)r=a.d
q=b.e
if(q==null)q=a.e
p=b.f
if(p==null)p=a.f
o=b.r
if(o==null)o=a.r
n=b.w
if(n==null)n=a.w
l=A.aN(a.x,l,l)
l.C(0,b.x)
return new A.aw(m,t,s,r,q,p,o,n,A.V(l,u.d,u.I))},
oT(a,b,c){var t,s,r,q,p,o,n,m=a.a,l=m.length
if(l!==6)throw A.b(B.i0)
a.m(0,1)
if(0>=l)return A.a(m,0)
t=m[0]
a.m(1,1)
if(1>=l)return A.a(m,1)
s=m[1]
a.m(2,1)
if(2>=l)return A.a(m,2)
r=m[2]
a.m(3,1)
if(3>=l)return A.a(m,3)
q=m[3]
p=a.n(4)
m=!0
if(t<63)if(s<=63)if(s>=t)if(r<=15){if(c)l=t!==0||s!==1
else l=!1
if(!l){if(q!==3)l=b||q!==0
else l=!1
if(!l)if(p<=31680)m=q===0&&p!==0}}if(m)throw A.b(B.jE)
m=u.z
m=A.m(m,m)
for(l=q===0,o=0;o<4;++o)if((r&B.c.a8(1,o))!==0){n=B.aO[o]
m.j(0,n,l?null:p)}return new A.az(t,s,A.V(m,u.d,u.I))},
rZ(a,b){var t=new A.l9(a),s=t.$2(b.e,!0),r=s.a,q=s.b,p=t.$2(b.f,!1)
return new A.dN(r,p.a,q,p.b)},
oA(a,b,c){var t,s,r,q,p,o,n,m=u.N,l=u.X,k=A.m(m,l),j=A.m(m,l)
l=a.c
m=a.d
A.d9(b,k,l,m,!0,null)
A.f4(c,j,B.q,l,m,null,!0,null)
m=u.f3
l=u.S
t=A.m(m,l)
for(s=J.at(c);s.t();){r=s.gA()
q=B.cJ.h(0,r.a)
if(q==null)continue
p=A.qd(B.cC,q,m)
r=r.b
o=0>r.a.length-1
if(o)A.d(B.b)
r=r.a
if(0>=r.length)return A.a(r,0)
n=r[0]
if(n>=128)t.j(0,p,n)
else t.Z(0,p)}a.bI(k,0)
a.bh(j)
A.ex(new A.a3(B.nX,u.eA.a(new A.lg(k)),u.ca),u.ez)
A.ex(new A.a3(B.cC,u.k3.a(new A.lh(j)),u.cC),m)
A.V(t,m,l)
return new A.fG()},
t_(a,b){var t=u.hp,s=A.m(u.S,t)
new A.lc(a,A.m(u.k,t),s).$1(b)
return s},
mE(a,b,c){return new A.lb(c,A.z(u.S),a).$1(b)},
oz(a,b,c){var t,s,r,q=c>b?c-1:b,p=a.a.b2(q),o=a.x
o===$&&A.f()
t=o.cw(p.br(q))
o=A.a6(t.d,u.B)
B.a.C(o,a.ck(p))
s=t.c
r=A.aN(A.d6(a,s,0).a,u.N,u.X)
r.j(0,"styleIndex",s)
A.d9(o,r,a.c,a.d,!0,A.rx(a))
return new A.hg(s,o,r)},
p_(a,b){var t=a.a
if(b)return B.cL.v(t)||B.pn.q(0,t)
return B.px.q(0,t)},
oB(a,b){var t,s,r,q,p,o,n={}
n.a=0
t=new A.li()
s=new A.lj(n,b,t,a)
r=A.h([],u.Y)
for(q=a.d;p=n.a,p<b.length;){o=b[p]
if(J.k(t.$1(o),0)){p=o.b
if(p.h(0,"tableRevisionSnapshot")!=null||J.k(p.h(0,"tableRevisionMarked"),!0))q.i(0,B.o)
if(J.k(p.h(0,"rowEnd"),!0)||J.k(p.h(0,"innerRowEnd"),!0)||J.k(p.h(0,"innerCellEnd"),!0))throw A.b(B.ee)
B.a.i(r,o.a);++n.a}else B.a.i(r,s.$1(1))}return r},
u4(a){var t,s,r,q,p,o=new A.lL(a)
if(B.a.ae(B.oA,new A.lK(o)))return null
t=o.$1(13837)
s=o.$1(37902)
r=o.$1(37903)
q=B.c.T(t,4)&3
p=B.c.T(t,6)&3
if(q===3||p===3)return null
switch(s){case 0:break
case-4:break
case-8:break
case-12:break
case-16:break
default:break}switch(r){case 0:break
case-4:break
case-8:break
case-12:break
case-16:break
case-20:break
default:break}if(!(p<3))return A.a(B.o1,p)
if(!(q<3))return A.a(B.nY,q)
o.$1(37904)
o.$1(37905)
o.$1(37918)
o.$1(37919)
J.k(o.$1(13413),0)
return new A.iH()},
M:function M(a,b){this.a=a
this.b=b},
hf:function hf(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
jg:function jg(a,b,c){var _=this
_.f=_.e=_.d=_.c=_.b=_.a=$
_.r=!1
_.x=_.w=null
_.y=a
_.Q=_.z=$
_.as=b
_.at=c
_.ax=!1
_.ay=null},
jh:function jh(){},
ji:function ji(){},
jj:function jj(){},
km:function km(a){this.a=a},
lr:function lr(){},
h6:function h6(a,b,c){var _=this
_.a=a
_.b=b
_.c=c
_.d=null},
kn:function kn(){},
eH:function eH(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
h7:function h7(a,b,c){this.a=a
this.b=b
this.c=c},
d3:function d3(a,b,c,d,e,f,g){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g},
bz:function bz(a,b){this.a=a
this.b=b},
kp:function kp(a){this.a=a},
ko:function ko(){},
lo:function lo(){},
lG:function lG(a){this.a=a},
lH:function lH(a){this.a=a},
lI:function lI(a){this.a=a},
bU:function bU(a,b,c){this.a=a
this.b=b
this.c=c},
kq:function kq(a){this.a=a},
kr:function kr(){},
ks:function ks(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j
_.z=k
_.Q=l
_.as=m
_.at=n
_.ax=o
_.ay=p
_.ch=q
_.CW=r
_.cy=_.cx=0
_.db=s
_.dx=!1
_.fx=_.fr=_.dy=0
_.fy=null
_.go=$},
kC:function kC(){},
kA:function kA(a){this.a=a},
ku:function ku(){},
kv:function kv(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
kw:function kw(){},
kB:function kB(a,b){this.a=a
this.b=b},
kt:function kt(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
kx:function kx(){},
ky:function ky(){},
kz:function kz(){},
bR:function bR(a,b,c,d,e,f,g,h,i){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i},
h2:function h2(a,b,c,d,e,f){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f},
eR:function eR(a,b,c,d,e,f,g,h,i){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i},
jP:function jP(a,b,c){this.a=a
this.b=b
this.c=c},
jR:function jR(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=0
_.r=$},
jU:function jU(){},
jV:function jV(){},
jW:function jW(){},
jX:function jX(){},
jY:function jY(a){this.a=a},
jZ:function jZ(a){this.a=a},
jS:function jS(){},
jT:function jT(){},
h1:function h1(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
h0:function h0(a,b){this.a=a
this.b=b},
lB:function lB(){},
kG:function kG(a){this.a=a},
kF:function kF(){},
kH:function kH(a,b){this.a=a
this.b=b},
jk:function jk(){this.c=this.b=this.a=0},
ag:function ag(a,b){this.a=a
this.b=b},
lw:function lw(){},
lt:function lt(){},
ll:function ll(a){this.a=a},
bX:function bX(a,b,c){this.a=a
this.b=b
this.c=c},
lm:function lm(){},
k0:function k0(a,b){this.a=a
this.b=b},
kK:function kK(a,b){this.a=a
this.b=b},
kI:function kI(a){this.a=a},
kJ:function kJ(a){this.a=a},
l1:function l1(a,b){this.a=a
this.b=b},
l_:function l_(a){this.a=a},
l0:function l0(a){this.a=a},
l2:function l2(a){this.a=a},
kL:function kL(){},
kM:function kM(){},
kN:function kN(){},
kZ:function kZ(a){this.a=a},
kR:function kR(){},
kS:function kS(){},
kT:function kT(a,b){this.a=a
this.b=b},
kU:function kU(){},
kV:function kV(a){this.a=a},
kW:function kW(a){this.a=a},
kX:function kX(a){this.a=a},
kY:function kY(a,b){this.a=a
this.b=b},
kO:function kO(a){this.a=a},
kP:function kP(a,b){this.a=a
this.b=b},
kQ:function kQ(a){this.a=a},
l4:function l4(){},
k3:function k3(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s,t,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.x=_.w=$
_.y=h
_.z=i
_.Q=j
_.as=k
_.at=l
_.ax=m
_.cx=_.CW=_.ch=_.ay=null
_.dx=_.db=_.cy=0
_.dy=n
_.fr=o
_.fx=p
_.fy=q
_.go=r
_.id=s
_.k1=0
_.k2=t
_.k3=a0
_.k4=a1
_.ok=a2
_.p1=a3
_.p2=a4
_.p3=a5
_.p4=a6
_.R8=a7
_.RG=a8
_.rx=a9
_.ry=b0
_.to=b1
_.x1=b2
_.x2=b3
_.xr=b4
_.y1=b5
_.y2=b6
_.aP=b7
_.al=b8
_.aJ=_.aW=_.R=$},
ke:function ke(){},
kf:function kf(){},
kg:function kg(){},
k9:function k9(){},
kb:function kb(a){this.a=a},
kd:function kd(a){this.a=a},
kc:function kc(a,b){this.a=a
this.b=b},
ka:function ka(a,b){this.a=a
this.b=b},
k8:function k8(a,b){this.a=a
this.b=b},
k5:function k5(a,b){this.a=a
this.b=b},
k6:function k6(a,b,c){this.a=a
this.b=b
this.c=c},
k7:function k7(a,b,c,d,e,f,g,h,i,j,k,l,m){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j
_.z=k
_.Q=l
_.as=m},
k4:function k4(a,b,c){this.a=a
this.b=b
this.c=c},
d0:function d0(a,b,c){this.a=a
this.b=b
this.c=c},
k_:function k_(a,b,c,d,e,f,g,h,i,j,k,l,m){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=i
_.y=j
_.z=k
_.Q=l
_.as=m},
lp:function lp(){},
lq:function lq(a){this.a=a},
lJ:function lJ(a,b,c,d,e){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e},
hj:function hj(a,b){this.a=a
this.b=b},
l6:function l6(){},
l7:function l7(a){this.a=a},
l5:function l5(){},
l8:function l8(){},
dN:function dN(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
bB:function bB(a,b){this.a=a
this.b=b},
hg:function hg(a,b,c){this.a=a
this.b=b
this.c=c},
l9:function l9(a){this.a=a},
la:function la(){},
lg:function lg(a){this.a=a},
lh:function lh(a){this.a=a},
lc:function lc(a,b,c){this.a=a
this.b=b
this.c=c},
ld:function ld(){},
le:function le(a,b,c){this.a=a
this.b=b
this.c=c},
lf:function lf(a,b,c){this.a=a
this.b=b
this.c=c},
lb:function lb(a,b,c){this.a=a
this.b=b
this.c=c},
li:function li(){},
lj:function lj(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
lL:function lL(a){this.a=a},
lK:function lK(a){this.a=a},
qX(a){var t=u.N
t=new A.jn(A.m(t,u.ix),A.h([],u.lL),A.m(t,u.fg))
t.eL(a)
return t},
r_(a,b){return a>0&&b>0&&a<=16384&&b<=16384&&a*b<=16777216},
qZ(a){var t,s,r,q,p,o,n,m,l,k,j,i=null,h=a.length
if(h<45)return i
for(t=0;t<8;++t)if(a[t]!==B.cE[t])return i
s=A.y(a)
if(s.getUint32(8,!1)!==13||s.getUint32(12,!1)!==1229472850)return i
r=s.getUint32(16,!1)
q=s.getUint32(20,!1)
if(!A.r_(r,q))return i
p=h-12
o=8
n=0
m=!1
for(;;){if(o<=p){++n
l=n<=4096}else l=!1
if(!l)break
k=s.getUint32(o,!1)
if(k>h-o-12)return i
j=s.getUint32(o+4,!1)
if(j===1633899596)return i
if(j===1229209940)m=!0
o+=k+12
if(j===1229278788)return k===0&&m&&o===h?new A.v(r,q):i}return i},
qY(a){var t,s,r,q,p,o,n,m,l,k,j=null,i=a.length,h=!0
if(i>=4){if(0>=i)return A.a(a,0)
if(a[0]===255){if(1>=i)return A.a(a,1)
if(a[1]===216){h=i-2
if(!(h>=0))return A.a(a,h)
h=a[h]!==255||B.f.gK(a)!==217}}}if(h)return j
t=A.y(a)
h=i-2
s=j
r=2
q=0
for(;;){if(r<h){++q
p=q<=4096}else p=!1
if(!p)break
A:{o=r+1
if(!(r>=0&&r<i))return A.a(a,r)
if(a[r]!==255)return j
r=o
for(;;){if(r<i){if(!(r>=0))return A.a(a,r)
p=a[r]===255}else p=!1
if(!p)break;++r}if(r>=i)return j
o=r+1
if(!(r>=0))return A.a(a,r)
n=a[r]
if(n===0||n===216||n===217)return j
if(n!==1)p=n>=208&&n<=215
else p=!0
if(p){r=o
break A}if(o>h)return j
m=t.getUint16(o,!1)
if(m<2||m>i-o)return j
if(n===192||n===193||n===194){if(m<8||s!=null)return j
l=t.getUint16(o+3,!1)
k=t.getUint16(o+5,!1)
if(!(k>0&&l>0&&k<=16384&&l<=16384&&k*l<=16777216))return j
s=new A.v(k,l)}if(n===218)return s
r=o+m}}return j},
mu(a,b){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f
a.ds()
t=""+b.a
s=b.f
r=s?' data-word-image-crop="not-reproduced"':""
q='<span data-word-image="unavailable" data-word-image-cp="'+t+'"'+r+">[Image preview unavailable]</span>"
p=a.f||s||a.r===0||a.d.w===0?null:a.d.hv(b.c)
o=null
if(p!=null&&a.d.e7(p)){s=b.r
n=s>0?s/15:p.b
s=b.w
m=s>0?s/15:p.c
if(!isFinite(n)||!isFinite(m)||n<=0||m<=0){n=96
m=96}l=n>m?n:m
if(l>2048){s=2048/l
n*=s
m*=s}s=b.e
k=s?"anchor-approximation":"inline"
r=p.a
j=B.c.bO(B.j.cz(n),1,2048)
i=B.c.bO(B.j.cz(m),1,2048)
s=s?"Floating image shown at its text anchor":"Embedded image"
h='<img data-word-image="'+k+'" data-word-image-cp="'+t+'" src="'+r+'" width="'+j+'" height="'+i+'" alt="'+s+'" style="max-width:100%;height:auto;object-fit:contain;vertical-align:middle;">'
s=h.length
g=B.c.bO(s-q.length,0,s)
if(g<=a.r&&a.d.hH(p,g)){a.r-=g
o=h}}f=b.d
t=f.c
if(t)a.P('<del data-word-image-revision="deleted" style="background-color:#ffe8e8;border:1px solid #b40000;"><span>Deleted image: </span>')
s=f.b
if(s)a.P('<ins data-word-image-revision="inserted" style="background-color:#e5f5e5;border:1px solid #267326;">')
a.P(o==null?q:o)
if(s)a.P("</ins>")
if(t)a.P("</del>")},
o5(a,b){var t,s,r,q,p,o=a.cx
if(!o.gaq(o)){t=b.cx
t=t.gaq(t)||a.b!==b.b||a.f!==b.f||a.r!==b.r||a.w!==b.w}else t=!0
if(t)return!1
for(t=b.cx,s=0;s<6;++s){r=B.aO[s]
if(r===B.bw)continue
q=o.h(0,r)
p=t.h(0,r)
if(q==null||p==null){if(q!=p)return!1}else if(q.a!==p.a||q.b!==p.b||q.c!==p.c||q.d!=p.d||q.e!==p.e||q.f!==p.f||q.r!==p.r)return!1}return!0},
o6(a){var t,s,r,q,p,o,n,m,l,k,j,i,h
if(a==null||a.a==="nil")return B.pR
t=a.c
s=a.d
if(t!=null){r=$.dX()
r=r.b.test(t)}else r=!1
q=r?t:null
if(s!=null){r=$.dX()
r=r.b.test(s)}else r=!1
p=r?s:null
r=a.a
o=r==="solid"
if(o)n=q
else if(r==="clear")n=p
else{m=A.ch("^pct([0-9]{1,2})$",!0)
l=m.cE(r==null?"":r)
if(l!=null&&q!=null&&p!=null){m=l.b
if(1>=m.length)return A.a(m,1)
m=m[1]
m.toString
k=A.mT(m,null)
for(m=100-k,j=0,i="";j<6;j=h){h=j+2
i+=B.e.bb(B.c.aX(B.j.bT((A.mT(B.e.ak(q,j,h),16)*k+A.mT(B.e.ak(p,j,h),16)*m)/100),16),2,"0")}n=i.charCodeAt(0)==0?i:i}else n=p}m=A.h([],u.s)
if(n!=null)m.push("background-color:#"+n)
return new A.dJ(m,o||r==="clear"?"":' data-word-shading="approximate"')},
b3:function b3(a,b,c,d,e,f,g,h){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h},
h9:function h9(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
jn:function jn(a,b,c){var _=this
_.a=a
_.b=b
_.c=c
_.w=_.r=_.f=_.e=_.d=0},
jo:function jo(a){this.a=a},
jp:function jp(){},
ic:function ic(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=0},
eK:function eK(a,b,c,d,e,f,g,h){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.Q=_.z=_.y=_.x=0},
jq:function jq(){},
jr:function jr(){},
jv:function jv(){},
jw:function jw(){},
jx:function jx(){},
jy:function jy(){},
jz:function jz(){},
jA:function jA(){},
jB:function jB(){},
ju:function ju(){},
jC:function jC(){},
jt:function jt(){},
jD:function jD(){},
jE:function jE(a){this.a=a},
js:function js(a){this.a=a},
dI:function dI(a,b,c,d,e,f){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=1},
eJ:function eJ(a,b,c,d){var _=this
_.a=a
_.b=b
_.c=c
_.d=d},
dJ:function dJ(a,b){this.a=a
this.b=b},
nV(a,b,c,d,e,f){var t=u.N,s=u.w,r=u.S
t=new A.j_(A.h([],u.dc),A.m(t,u.C),A.h([],u.l),A.m(u.n4,u.ic),A.m(s,r),A.m(s,r),A.z(t),A.h([],u.n))
t.eJ(a,b,c,d,e,f)
return t},
qJ(a){var t=a.e
return t.length!==0&&B.a.ae(t,new A.j1())},
j_:function j_(a,b,c,d,e,f,g,h){var _=this
_.a=a
_.b=b
_.c=c
_.d=d
_.e=e
_.f=f
_.r=g
_.w=h
_.x=!1},
j2:function j2(){},
j3:function j3(){},
j4:function j4(){},
j5:function j5(){},
j6:function j6(){},
j7:function j7(){},
j8:function j8(){},
ja:function ja(){},
j9:function j9(a){this.a=a},
j1:function j1(){},
j0:function j0(){},
iZ:function iZ(a,b){this.a=a
this.b=b},
y(a){var t=a.BYTES_PER_ELEMENT,s=A.bO(0,null,B.c.V(a.byteLength,t))
return J.n6(B.f.gan(a),a.byteOffset+0*t,s*t)},
B(a,b,c){var t=a.BYTES_PER_ELEMENT
c=A.bO(b,c,B.c.V(a.byteLength,t))
return J.dY(B.f.gan(a),a.byteOffset+b*t,(c-b)*t)},
pf(a){return v.mangledGlobalNames[a]},
t8(a,b,c,d){u.Z.a(a)
A.A(d)
if(d>=2)return a.$2(b,c)
if(d===1)return a.$1(b)
return a.$0()},
ur(a){var t=A.p8(a.cK(a.gl(0)).ei(),1)
return t},
p8(a,b){var t=A.t0(a,b)
return t},
t0(a,b){var t,s,r,q,p,o,n,m,l,k,j,i,h,g=b&65535,f=b>>>16,e=a.length
for(t=e,s=0;t>0;){r=t<3800?t:3800
t-=r
q=s+r
p=q-8
for(;s<=p;g=h){if(!(s>=0&&s<e))return A.a(a,s)
g+=a[s]
o=s+1
if(!(o<e))return A.a(a,o)
n=g+a[o]
o=s+2
if(!(o<e))return A.a(a,o)
m=n+a[o]
o=s+3
if(!(o<e))return A.a(a,o)
l=m+a[o]
o=s+4
if(!(o<e))return A.a(a,o)
k=l+a[o]
o=s+5
if(!(o<e))return A.a(a,o)
j=k+a[o]
o=s+6
if(!(o<e))return A.a(a,o)
i=j+a[o]
o=s+7
if(!(o<e))return A.a(a,o)
h=i+a[o]
f=f+g+n+m+l+k+j+i+h
s+=8}for(;s<q;++s){if(!(s>=0&&s<e))return A.a(a,s)
g+=a[s]
f+=g}g=B.c.L(g,65521)
f=B.c.L(f,65521)}return(f<<16|g)>>>0},
mR(a,b){var t,s,r,q
if(u.p.b(a)&&a.length>=32)return A.te(a,b)
t=J.am(a)
s=t.gl(a)
b^=4294967295
for(r=0;s>=8;){q=r+1
b=B.p[(b^t.h(a,r))&255]^b>>>8
r=q+1
b=B.p[(b^t.h(a,q))&255]^b>>>8
q=r+1
b=B.p[(b^t.h(a,r))&255]^b>>>8
r=q+1
b=B.p[(b^t.h(a,q))&255]^b>>>8
q=r+1
b=B.p[(b^t.h(a,r))&255]^b>>>8
r=q+1
b=B.p[(b^t.h(a,q))&255]^b>>>8
q=r+1
b=B.p[(b^t.h(a,r))&255]^b>>>8
r=q+1
b=B.p[(b^t.h(a,q))&255]^b>>>8
s-=8}if(s>0)do{q=r+1
b=B.p[(b^t.h(a,r))&255]^b>>>8
if(--s,s>0){r=q
continue}else break}while(!0)
return(b^4294967295)>>>0},
t7(a){var t,s,r,q,p,o,n,m=new Uint32Array(8192)
for(t=0;t<256;++t){s=a[t]
if(!(t<8192))return A.a(m,t)
m[t]=s}for(r=1;r<32;++r)for(s=(r-1)*256,q=r*256,t=0;t<256;++t){p=s+t
if(!(p>=0&&p<8192))return A.a(m,p)
o=m[p]
p=q+t
n=m[o&255]
if(!(p<8192))return A.a(m,p)
m[p]=(o>>>8^n)>>>0}return m},
te(c7,c8){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8,b9,c0,c1,c2,c3,c4,c5,c6=$.p0
if(c6==null)c6=$.p0=A.t7(B.p)
t=c7.length
s=J.n6(B.f.gan(c7),c7.byteOffset,t)
r=c8^4294967295
q=t-32
for(p=0;p<=q;){o=r^s.getUint32(p,!0)
n=s.getUint32(p+4,!0)
m=s.getUint32(p+8,!0)
l=s.getUint32(p+12,!0)
k=s.getUint32(p+16,!0)
j=s.getUint32(p+20,!0)
i=s.getUint32(p+24,!0)
h=s.getUint32(p+28,!0)
g=c6[7936+(o&255)]
f=c6[7680+(o>>>8&255)]
e=c6[7424+(o>>>16&255)]
d=7168+(o>>>24)
if(!(d<8192))return A.a(c6,d)
d=c6[d]
c=c6[6912+(n&255)]
b=c6[6656+(n>>>8&255)]
a=c6[6400+(n>>>16&255)]
a0=6144+(n>>>24)
if(!(a0<8192))return A.a(c6,a0)
a0=c6[a0]
a1=c6[5888+(m&255)]
a2=c6[5632+(m>>>8&255)]
a3=c6[5376+(m>>>16&255)]
a4=5120+(m>>>24)
if(!(a4<8192))return A.a(c6,a4)
a4=c6[a4]
a5=c6[4864+(l&255)]
a6=c6[4608+(l>>>8&255)]
a7=c6[4352+(l>>>16&255)]
a8=4096+(l>>>24)
if(!(a8<8192))return A.a(c6,a8)
a8=c6[a8]
a9=c6[3840+(k&255)]
b0=c6[3584+(k>>>8&255)]
b1=c6[3328+(k>>>16&255)]
b2=3072+(k>>>24)
if(!(b2<8192))return A.a(c6,b2)
b2=c6[b2]
b3=c6[2816+(j&255)]
b4=c6[2560+(j>>>8&255)]
b5=c6[2304+(j>>>16&255)]
b6=2048+(j>>>24)
if(!(b6<8192))return A.a(c6,b6)
b6=c6[b6]
b7=c6[1792+(i&255)]
b8=c6[1536+(i>>>8&255)]
b9=c6[1280+(i>>>16&255)]
c0=1024+(i>>>24)
if(!(c0<8192))return A.a(c6,c0)
c0=c6[c0]
c1=c6[768+(h&255)]
c2=c6[512+(h>>>8&255)]
c3=c6[256+(h>>>16&255)]
c4=h>>>24
if(!(c4<8192))return A.a(c6,c4)
r=g^f^e^d^c^b^a^a0^a1^a2^a3^a4^a5^a6^a7^a8^a9^b0^b1^b2^b3^b4^b5^b6^b7^b8^b9^c0^c1^c2^c3^c6[c4]
p+=32}for(;p<t;p=c5){c5=p+1
r=c6[(r^c7[p])&255]^r>>>8}return(r^4294967295)>>>0},
dU(a){var t,s,r,q=A.h([],u.t)
for(t=new A.c_(a),s=u.gS,t=new A.aH(t,t.gl(0),s.k("aH<J.E>")),s=s.k("J.E");t.t();){r=t.d
q.push(A.u0(r==null?s.a(r):r))}return A.ai(q,0,null)},
u0(a){var t,s
if(a<=127)return a>=97&&a<=122?a-32:a
if(a>=55296&&a<=57343)return a
t=!0
if(!(a>=8064&&a<=8071))if(!(a>=8080&&a<=8087))t=a>=8096&&a<=8103
if(t)return a+8
switch(a){case 8115:return 8124
case 8131:return 8140
case 8179:return 8188}s=A.L(a).toUpperCase()
t=s.length
if(t===1){if(0>=t)return A.a(s,0)
t=s.charCodeAt(0)}else t=a
return t},
uQ(a){var t,s,r,q,p,o,n=a.length
if(n!==80)return null
t=A.y(a)
if(t.getUint32(0,!0)!==40||t.getInt32(4,!0)!==8||Math.abs(t.getInt32(8,!0))!==8||t.getUint16(12,!0)!==1||t.getUint16(14,!0)!==1||t.getUint32(16,!0)!==0||!B.pi.q(0,t.getUint32(20,!0))||!B.pw.q(0,t.getUint32(32,!0))||t.getUint32(36,!0)>2)return null
s=t.getUint32(40,!0)
r=t.getUint32(44,!0)
if(!(s===0&&r===16777215))q=s===16777215&&r===0
else q=!0
if(!q)return null
n=14+n
p=new Uint8Array(n)
o=A.y(p)
o.$flags&2&&A.q(o,10)
o.setUint16(0,19778,!0)
o.setUint32(2,n,!0)
o.setUint32(10,62,!0)
B.f.aH(p,14,n,a)
return B.f.a0(p)},
oJ(a,b){u.hD.a(a)
A.da(b)
return A.uB(a,b==null?null:b)},
uE(){var t,s=v.G
if(typeof A.mV()=="function")A.d(A.au("Attempting to rewrap a JS function.",null))
t=function(a,b){return function(c,d){return a(b,c,d,arguments.length)}}(A.t8,A.mV())
t[$.mZ()]=A.mV()
s.legacyDocExtractText=t
s.legacyDocParserApiVersion=1},
uB(a2,a3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1=null
try{t=!0
if(a3!=null&&a3.length!==0){s=B.aj.hq(a3,a1)
if(!u.O.b(s))throw A.b(B.hU)
r=s.h(0,"includeHiddenText")
if(A.lA(r))t=r}q=A.up(a2,t)
g=q.b
f=q.c
e=q.a
d=u.s
p=A.h([],d)
for(c=q.d,b=c.length,a=0;a<b;++a){o=c[a]
J.aW(p,o.b)}n=A.h([],d)
for(d=q.e,c=d.length,a=0;a<d.length;d.length===c||(0,A.w)(d),++a){m=d[a]
J.aW(n,m.b)}p=B.aj.e8(A.dC(["ok",!0,"kind",g.b,"source",f.b,"text",e,"warnings",p,"limitations",n],u.N,u.K),a1)
return p}catch(a0){p=A.a4(a0)
if(p instanceof A.cC){l=p
return A.hq("encrypted",l.a,a1)}else if(p instanceof A.dA){k=p
return A.hq("unsupported",k.a,k.d)}else if(p instanceof A.fz){j=p
return A.hq("notLegacyWord",j.a,j.d)}else if(p instanceof A.c){i=p
return A.hq("invalid",i.a,a1)}else{h=p
p=A.hq("internal",A.E(h),a1)
return p}}},
hq(a,b,c){var t=u.N,s=A.m(t,t)
s.j(0,"type",a)
s.j(0,"message",b)
if(c!=null)s.j(0,"kind",c.b)
return B.aj.e8(A.dC(["ok",!1,"error",s],t,u.K),null)}},B={}
var w=[A,J,B]
var $={}
A.mf.prototype={}
J.fn.prototype={
ag(a,b){return a===b},
gX(a){return A.cg(a)},
u(a){return"Instance of '"+A.fM(a)+"'"},
gar(a){return A.dd(A.mL(this))}}
J.e7.prototype={
u(a){return String(a)},
by(a,b){return b||a},
gX(a){return a?519018:218159},
gar(a){return A.dd(u.y)},
$iaf:1,
$io:1}
J.e9.prototype={
ag(a,b){return null==b},
u(a){return"null"},
gX(a){return 0},
$iaf:1}
J.eb.prototype={$iaE:1}
J.c2.prototype={
gX(a){return 0},
u(a){return String(a)}}
J.fL.prototype={}
J.cT.prototype={}
J.bD.prototype={
u(a){var t=a[$.ph()]
if(t==null)t=a[$.mZ()]
if(t==null)return this.ew(a)
return"JavaScript function for "+J.cp(t)},
$icv:1}
J.dr.prototype={
gX(a){return 0},
u(a){return String(a)}}
J.ds.prototype={
gX(a){return 0},
u(a){return String(a)}}
J.n.prototype={
i(a,b){A.N(a).c.a(b)
a.$flags&1&&A.q(a,29)
a.push(b)},
cG(a,b,c){var t,s,r
A.N(a).k("l<1>").a(c)
a.$flags&1&&A.q(a,"insertAll",2)
t=a.length
A.nP(b,0,t,"index")
s=c.length
a.length=t+s
r=b+s
this.aC(a,r,a.length,a,b)
this.aH(a,b,r,c)},
hE(a){a.$flags&1&&A.q(a,"removeLast",1)
if(a.length===0)throw A.b(A.ht(a,-1))
return a.pop()},
bv(a,b){A.N(a).k("o(1)").a(b)
a.$flags&1&&A.q(a,16)
this.fW(a,b,!0)},
fW(a,b,c){var t,s,r,q,p
A.N(a).k("o(1)").a(b)
t=[]
s=a.length
for(r=0;r<s;++r){q=a[r]
if(!b.$1(q))t.push(q)
if(a.length!==s)throw A.b(A.a5(a))}p=t.length
if(p===s)return
this.sl(a,p)
for(r=0;r<t.length;++r)a[r]=t[r]},
cR(a,b){var t=A.N(a)
return new A.a3(a,t.k("o(1)").a(b),t.k("a3<1>"))},
C(a,b){var t
A.N(a).k("l<1>").a(b)
a.$flags&1&&A.q(a,"addAll",2)
if(Array.isArray(b)){this.eP(a,b)
return}for(t=J.at(b);t.t();)a.push(t.gA())},
eP(a,b){var t,s
u.dG.a(b)
t=b.length
if(t===0)return
if(a===b)throw A.b(A.a5(a))
for(s=0;s<t;++s)a.push(b[s])},
W(a){a.$flags&1&&A.q(a,"clear","clear")
a.length=0},
bu(a,b,c){var t=A.N(a)
return new A.X(a,t.ad(c).k("1(2)").a(b),t.k("@<1>").ad(c).k("X<1,2>"))},
aE(a,b){var t,s=A.bJ(a.length,"",!1,u.N)
for(t=0;t<a.length;++t)this.j(s,t,A.E(a[t]))
return s.join(b)},
eh(a,b){return A.bw(a,0,A.lP(b,"count",u.S),A.N(a).c)},
bY(a,b){return A.bw(a,b,null,A.N(a).c)},
bs(a,b,c,d){var t,s,r
d.a(b)
A.N(a).ad(d).k("1(1,2)").a(c)
t=a.length
for(s=b,r=0;r<t;++r){s=c.$2(s,a[r])
if(a.length!==t)throw A.b(A.a5(a))}return s},
cF(a,b){var t,s,r
A.N(a).k("o(1)").a(b)
t=a.length
for(s=0;s<t;++s){r=a[s]
if(b.$1(r))return r
if(a.length!==t)throw A.b(A.a5(a))}throw A.b(A.bj())},
a1(a,b){if(!(b>=0&&b<a.length))return A.a(a,b)
return a[b]},
aT(a,b,c){if(b<0||b>a.length)throw A.b(A.ab(b,0,a.length,"start",null))
if(c==null)c=a.length
else if(c<b||c>a.length)throw A.b(A.ab(c,b,a.length,"end",null))
if(b===c)return A.h([],A.N(a))
return A.h(a.slice(b,c),A.N(a))},
gY(a){if(a.length>0)return a[0]
throw A.b(A.bj())},
gK(a){var t=a.length
if(t>0)return a[t-1]
throw A.b(A.bj())},
gbX(a){var t=a.length
if(t===1){if(0>=t)return A.a(a,0)
return a[0]}if(t===0)throw A.b(A.bj())
throw A.b(A.qg())},
aL(a,b,c){a.$flags&1&&A.q(a,18)
A.bO(b,c,a.length)
a.splice(b,c-b)},
aC(a,b,c,d,e){var t,s,r,q
A.N(a).k("l<1>").a(d)
a.$flags&2&&A.q(a,5)
A.bO(b,c,a.length)
t=c-b
if(t===0)return
A.bN(e,"skipCount")
s=d
r=J.am(s)
if(e+t>r.gl(s))throw A.b(A.nr())
if(e<b)for(q=t-1;q>=0;--q)a[b+q]=r.h(s,e+q)
else for(q=0;q<t;++q)a[b+q]=r.h(s,e+q)},
aH(a,b,c,d){return this.aC(a,b,c,d,0)},
J(a,b){var t,s
A.N(a).k("o(1)").a(b)
t=a.length
for(s=0;s<t;++s){if(b.$1(a[s]))return!0
if(a.length!==t)throw A.b(A.a5(a))}return!1},
ae(a,b){var t,s
A.N(a).k("o(1)").a(b)
t=a.length
for(s=0;s<t;++s){if(!b.$1(a[s]))return!1
if(a.length!==t)throw A.b(A.a5(a))}return!0},
ac(a,b){var t,s,r,q,p,o=A.N(a)
o.k("e(1,1)?").a(b)
a.$flags&2&&A.q(a,"sort")
t=a.length
if(t<2)return
if(b==null)b=J.tw()
if(t===2){s=a[0]
r=a[1]
o=b.$2(s,r)
if(typeof o!=="number")return o.M()
if(o>0){a[0]=r
a[1]=s}return}q=0
if(o.c.b(null))for(p=0;p<a.length;++p)if(a[p]===void 0){a[p]=null;++q}a.sort(A.uj(b,2))
if(q>0)this.fX(a,q)},
bz(a){return this.ac(a,null)},
fX(a,b){var t,s=a.length
for(;t=s-1,s>0;s=t)if(a[t]===null){a[t]=void 0;--b
if(b===0)break}},
q(a,b){var t
for(t=0;t<a.length;++t)if(J.k(a[t],b))return!0
return!1},
gai(a){return a.length!==0},
u(a){return A.i1(a,"[","]")},
gE(a){return new J.cr(a,a.length,A.N(a).k("cr<1>"))},
gX(a){return A.cg(a)},
gl(a){return a.length},
sl(a,b){a.$flags&1&&A.q(a,"set length","change the length of")
if(b>a.length)A.N(a).c.a(null)
a.length=b},
h(a,b){if(!(b>=0&&b<a.length))throw A.b(A.ht(a,b))
return a[b]},
j(a,b,c){A.N(a).c.a(c)
a.$flags&2&&A.q(a)
if(!(b>=0&&b<a.length))throw A.b(A.ht(a,b))
a[b]=c},
$ib6:1,
$iC:1,
$il:1,
$ir:1}
J.fo.prototype={
hO(a){var t,s,r
if(!Array.isArray(a))return null
t=a.$flags|0
if((t&4)!==0)s="const, "
else if((t&2)!==0)s="unmodifiable, "
else s=(t&1)!==0?"fixed, ":""
r="Instance of '"+A.fM(a)+"'"
if(s==="")return r
return r+" ("+s+"length: "+a.length+")"}}
J.i2.prototype={}
J.cr.prototype={
gA(){var t=this.d
return t==null?this.$ti.c.a(t):t},
t(){var t,s=this,r=s.a,q=r.length
if(s.b!==q){r=A.w(r)
throw A.b(r)}t=s.c
if(t>=q){s.d=null
return!1}s.d=r[t]
s.c=t+1
return!0},
$iR:1}
J.dq.prototype={
U(a,b){var t
A.mH(b)
if(a<b)return-1
else if(a>b)return 1
else if(a===b){if(a===0){t=this.gbQ(b)
if(this.gbQ(a)===t)return 0
if(this.gbQ(a))return-1
return 1}return 0}else if(isNaN(a)){if(isNaN(b))return 0
return 1}else return-1},
gbQ(a){return a===0?1/a<0:a<0},
cP(a){var t
if(a>=-2147483648&&a<=2147483647)return a|0
if(isFinite(a)){t=a<0?Math.ceil(a):Math.floor(a)
return t+0}throw A.b(A.aO(""+a+".toInt()"))},
cz(a){var t,s
if(a>=0){if(a<=2147483647){t=a|0
return a===t?t:t+1}}else if(a>=-2147483648)return a|0
s=Math.ceil(a)
if(isFinite(s))return s
throw A.b(A.aO(""+a+".ceil()"))},
bT(a){if(a>0){if(a!==1/0)return Math.round(a)}else if(a>-1/0)return 0-Math.round(0-a)
throw A.b(A.aO(""+a+".round()"))},
bO(a,b,c){if(B.c.U(b,c)>0)throw A.b(A.cn(b))
if(this.U(a,b)<0)return b
if(this.U(a,c)>0)return c
return a},
hN(a,b){var t
if(b>20)throw A.b(A.ab(b,0,20,"fractionDigits",null))
t=a.toFixed(b)
if(a===0&&this.gbQ(a))return"-"+t
return t},
aX(a,b){var t,s,r,q,p
if(b<2||b>36)throw A.b(A.ab(b,2,36,"radix",null))
t=a.toString(b)
s=t.length
r=s-1
if(!(r>=0))return A.a(t,r)
if(t.charCodeAt(r)!==41)return t
q=/^([\da-z]+)(?:\.([\da-z]+))?\(e\+(\d+)\)$/.exec(t)
if(q==null)A.d(A.aO("Unexpected toString result: "+t))
s=q.length
if(1>=s)return A.a(q,1)
t=q[1]
if(3>=s)return A.a(q,3)
p=+q[3]
s=q[2]
if(s!=null){t+=s
p-=s.length}return t+B.e.ab("0",p)},
u(a){if(a===0&&1/a<0)return"-0.0"
else return""+a},
gX(a){var t,s,r,q,p=a|0
if(a===p)return p&536870911
t=Math.abs(a)
s=Math.log(t)/0.6931471805599453|0
r=Math.pow(2,s)
q=t<1?t/r:r/t
return((q*9007199254740992|0)+(q*3542243181176521|0))*599197+s*1259&536870911},
L(a,b){var t=a%b
if(t===0)return 0
if(t>0)return t
if(b<0)return t-b
else return t+b},
V(a,b){if((a|0)===a)if(b>=1||b<-1)return a/b|0
return this.dY(a,b)},
D(a,b){return(a|0)===a?a/b|0:this.dY(a,b)},
dY(a,b){var t=a/b
if(t>=-2147483648&&t<=2147483647)return t|0
if(t>0){if(t!==1/0)return Math.floor(t)}else if(t>-1/0)return Math.ceil(t)
throw A.b(A.aO("Result of truncating division is "+A.E(t)+": "+A.E(a)+" ~/ "+b))},
a_(a,b){if(b<0)throw A.b(A.cn(b))
return b>31?0:a<<b>>>0},
a8(a,b){return b>31?0:a<<b>>>0},
aQ(a,b){var t
if(b<0)throw A.b(A.cn(b))
if(a>0)t=this.bm(a,b)
else{t=b>31?31:b
t=a>>t>>>0}return t},
T(a,b){var t
if(a>0)t=this.bm(a,b)
else{t=b>31?31:b
t=a>>t>>>0}return t},
cq(a,b){if(0>b)throw A.b(A.cn(b))
return this.bm(a,b)},
bm(a,b){return b>31?0:a>>>b},
gar(a){return A.dd(u.cZ)},
$ial:1,
$iT:1,
$iaD:1}
J.e8.prototype={
af(a,b){var t=this.a_(1,b-1)
return((a&t-1)>>>0)-((a&t)>>>0)},
gbN(a){var t,s=a<0?-a-1:a,r=s
for(t=32;r>=4294967296;){r=this.D(r,4294967296)
t+=32}return t-Math.clz32(r)},
gar(a){return A.dd(u.S)},
$iaf:1,
$ie:1}
J.fp.prototype={
gar(a){return A.dd(u.i)},
$iaf:1}
J.c1.prototype={
cv(a,b,c){var t=b.length
if(c>t)throw A.b(A.ab(c,0,t,null,null))
return new A.hh(b,a,c)},
e2(a,b){return this.cv(a,b,0)},
aR(a,b){var t=b.length
if(t>a.length)return!1
return b===a.substring(0,t)},
ak(a,b,c){return a.substring(b,A.bO(b,c,a.length))},
bA(a,b){return this.ak(a,b,null)},
ej(a){var t,s,r,q=a.trim(),p=q.length
if(p===0)return q
if(0>=p)return A.a(q,0)
if(q.charCodeAt(0)===133){t=J.nx(q,1)
if(t===p)return""}else t=0
s=p-1
if(!(s>=0))return A.a(q,s)
r=q.charCodeAt(s)===133?J.ny(q,s):p
if(t===0&&r===p)return q
return q.substring(t,r)},
ek(a){var t=a.trimStart(),s=t.length
if(s===0)return t
if(0>=s)return A.a(t,0)
if(t.charCodeAt(0)!==133)return t
return t.substring(J.nx(t,1))},
aY(a){var t,s=a.trimEnd(),r=s.length
if(r===0)return s
t=r-1
if(!(t>=0))return A.a(s,t)
if(s.charCodeAt(t)!==133)return s
return s.substring(0,J.ny(s,t))},
ab(a,b){var t,s
if(0>=b)return""
if(b===1||a.length===0)return a
if(b!==b>>>0)throw A.b(B.d1)
for(t=a,s="";;){if((b&1)===1)s=t+s
b=b>>>1
if(b===0)break
t+=t}return s},
bb(a,b,c){var t=b-a.length
if(t<=0)return a
return this.ab(c,t)+a},
q(a,b){return A.uI(a,b,0)},
U(a,b){var t
A.aC(b)
if(a===b)t=0
else t=a<b?-1:1
return t},
u(a){return a},
gX(a){var t,s,r
for(t=a.length,s=0,r=0;r<t;++r){s=s+a.charCodeAt(r)&536870911
s=s+((s&524287)<<10)&536870911
s^=s>>6}s=s+((s&67108863)<<3)&536870911
s^=s>>11
return s+((s&16383)<<15)&536870911},
gar(a){return A.dd(u.N)},
gl(a){return a.length},
$ib6:1,
$iaf:1,
$ial:1,
$iiU:1,
$ip:1}
A.b1.prototype={
i(a,b){var t
u.L.a(b)
t=u.p.b(b)?b:new Uint8Array(A.a0(b))
B.a.i(this.b,t)
this.a=this.a+t.length},
b0(a){var t=new Uint8Array(1)
t[0]=a
B.a.i(this.b,t);++this.a},
aG(){var t,s,r,q,p,o,n,m=this,l=m.a
if(l===0)return $.px()
t=m.b
s=t.length
if(s===1){if(0>=s)return A.a(t,0)
r=t[0]
m.a=0
B.a.W(t)
return r}r=new Uint8Array(l)
for(q=0,p=0;p<t.length;t.length===s||(0,A.w)(t),++p,q=n){o=t[p]
n=q+o.length
B.f.aH(r,q,n,o)}m.a=0
B.a.W(t)
return r},
gl(a){return this.a},
$ipR:1}
A.dt.prototype={
u(a){return"LateInitializationError: "+this.a}}
A.c_.prototype={
gl(a){return this.a.length},
h(a,b){var t=this.a
if(!(b>=0&&b<t.length))return A.a(t,b)
return t.charCodeAt(b)}}
A.iV.prototype={}
A.C.prototype={}
A.W.prototype={
gE(a){var t=this
return new A.aH(t,t.gl(t),A.u(t).k("aH<W.E>"))},
gaq(a){return this.gl(this)===0},
ae(a,b){var t,s,r=this
A.u(r).k("o(W.E)").a(b)
t=r.gl(r)
for(s=0;s<t;++s){if(!b.$1(r.a1(0,s)))return!1
if(t!==r.gl(r))throw A.b(A.a5(r))}return!0},
J(a,b){var t,s,r=this
A.u(r).k("o(W.E)").a(b)
t=r.gl(r)
for(s=0;s<t;++s){if(b.$1(r.a1(0,s)))return!0
if(t!==r.gl(r))throw A.b(A.a5(r))}return!1},
aE(a,b){var t,s,r,q=this,p=q.gl(q)
if(b.length!==0){if(p===0)return""
t=A.E(q.a1(0,0))
if(p!==q.gl(q))throw A.b(A.a5(q))
for(s=t,r=1;r<p;++r){s=s+b+A.E(q.a1(0,r))
if(p!==q.gl(q))throw A.b(A.a5(q))}return s.charCodeAt(0)==0?s:s}else{for(r=0,s="";r<p;++r){s+=A.E(q.a1(0,r))
if(p!==q.gl(q))throw A.b(A.a5(q))}return s.charCodeAt(0)==0?s:s}},
ba(a){return this.aE(0,"")},
bu(a,b,c){var t=A.u(this)
return new A.X(this,t.ad(c).k("1(W.E)").a(b),t.k("@<W.E>").ad(c).k("X<1,2>"))},
ef(a,b){var t,s,r,q=this
A.u(q).k("W.E(W.E,W.E)").a(b)
t=q.gl(q)
if(t===0)throw A.b(A.bj())
s=q.a1(0,0)
for(r=1;r<t;++r){s=b.$2(s,q.a1(0,r))
if(t!==q.gl(q))throw A.b(A.a5(q))}return s},
aM(a){var t,s=this,r=A.iN(A.u(s).k("W.E"))
for(t=0;t<s.gl(s);++t)r.i(0,s.a1(0,t))
return r}}
A.cS.prototype={
eI(a,b,c,d){var t,s=this.b
A.bN(s,"start")
t=this.c
if(t!=null){A.bN(t,"end")
if(s>t)throw A.b(A.ab(s,0,t,"start",null))}},
gfa(){var t=J.an(this.a),s=this.c
if(s==null||s>t)return t
return s},
gh6(){var t=J.an(this.a),s=this.b
if(s>t)return t
return s},
gl(a){var t,s=J.an(this.a),r=this.b
if(r>=s)return 0
t=this.c
if(t==null||t>=s)return s-r
return t-r},
a1(a,b){var t=this,s=t.gh6()+b
if(b<0||s>=t.gfa())throw A.b(A.hZ(b,t.gl(0),t,null,"index"))
return J.n7(t.a,s)},
bY(a,b){var t,s,r=this
A.bN(b,"count")
t=r.b+b
s=r.c
if(s!=null&&t>=s)return new A.cu(r.$ti.k("cu<1>"))
return A.bw(r.a,t,s,r.$ti.c)},
hM(a,b){var t,s,r,q=this,p=q.b,o=q.a,n=J.am(o),m=n.gl(o),l=q.c
if(l!=null&&l<m)m=l
t=m-p
if(t<=0){o=q.$ti.c
return b?J.nv(0,o):J.nu(0,o)}s=A.bJ(t,n.a1(o,p),b,q.$ti.c)
for(r=1;r<t;++r){B.a.j(s,r,n.a1(o,p+r))
if(n.gl(o)<m)throw A.b(A.a5(q))}return s},
hL(a){return this.hM(0,!0)}}
A.aH.prototype={
gA(){var t=this.d
return t==null?this.$ti.c.a(t):t},
t(){var t,s=this,r=s.a,q=J.am(r),p=q.gl(r)
if(s.b!==p)throw A.b(A.a5(r))
t=s.c
if(t>=p){s.d=null
return!1}s.d=q.a1(r,t);++s.c
return!0},
$iR:1}
A.bK.prototype={
gE(a){return new A.en(J.at(this.a),this.b,A.u(this).k("en<1,2>"))},
gl(a){return J.an(this.a)}}
A.e2.prototype={$iC:1}
A.en.prototype={
t(){var t=this,s=t.b
if(s.t()){t.a=t.c.$1(s.gA())
return!0}t.a=null
return!1},
gA(){var t=this.a
return t==null?this.$ti.y[1].a(t):t},
$iR:1}
A.X.prototype={
gl(a){return J.an(this.a)},
a1(a,b){return this.b.$1(J.n7(this.a,b))}}
A.a3.prototype={
gE(a){return new A.cU(J.at(this.a),this.b,this.$ti.k("cU<1>"))}}
A.cU.prototype={
t(){var t,s
for(t=this.a,s=this.b;t.t();)if(s.$1(t.gA()))return!0
return!1},
gA(){return this.a.gA()},
$iR:1}
A.cu.prototype={
gE(a){return B.cT},
gl(a){return 0},
J(a,b){this.$ti.k("o(1)").a(b)
return!1}}
A.e3.prototype={
t(){return!1},
gA(){throw A.b(A.bj())},
$iR:1}
A.eE.prototype={
gE(a){return new A.bQ(J.at(this.a),this.$ti.k("bQ<1>"))}}
A.bQ.prototype={
t(){var t,s
for(t=this.a,s=this.$ti.c;t.t();)if(s.b(t.gA()))return!0
return!1},
gA(){return this.$ti.c.a(this.a.gA())},
$iR:1}
A.e5.prototype={
gl(a){var t=this.a
return t.gl(t)},
gE(a){var t=this.a
return new A.e6(t.gE(t),this.b,A.u(this).k("e6<1>"))}}
A.e1.prototype={$iC:1}
A.e6.prototype={
t(){if(++this.c>=0&&this.a.t())return!0
this.c=-2
return!1},
gA(){var t=this.c
return t>=0?new A.v(this.b+t,this.a.gA()):A.d(A.bj())},
$iR:1}
A.aS.prototype={
sl(a,b){throw A.b(A.aO("Cannot change the length of a fixed-length list"))},
i(a,b){A.ak(a).k("aS.E").a(b)
throw A.b(A.aO("Cannot add to a fixed-length list"))}}
A.bx.prototype={
j(a,b,c){A.u(this).k("bx.E").a(c)
throw A.b(A.aO("Cannot modify an unmodifiable list"))},
sl(a,b){throw A.b(A.aO("Cannot change the length of an unmodifiable list"))},
i(a,b){A.u(this).k("bx.E").a(b)
throw A.b(A.aO("Cannot add to an unmodifiable list"))},
ac(a,b){A.u(this).k("e(bx.E,bx.E)?").a(b)
throw A.b(A.aO("Cannot modify an unmodifiable list"))}}
A.dH.prototype={}
A.cQ.prototype={
gl(a){return J.an(this.a)},
a1(a,b){var t=this.a,s=J.am(t)
return s.a1(t,s.gl(t)-1-b)}}
A.v.prototype={$r:"+(1,2)",$s:1}
A.eS.prototype={$r:"+input,scan(1,2)",$s:2}
A.az.prototype={$r:"+(1,2,3)",$s:3}
A.by.prototype={$r:"+bottom,left,right,top(1,2,3,4)",$s:4}
A.dM.prototype={$r:"+(1,2,3,4,5)",$s:5}
A.eT.prototype={$r:"+anchor,width,wrap,x,y(1,2,3,4,5)",$s:6}
A.e0.prototype={}
A.dn.prototype={
gaq(a){return this.gl(this)===0},
gai(a){return this.gl(this)!==0},
u(a){return A.iP(this)},
j(a,b,c){var t=A.u(this)
t.c.a(b)
t.y[1].a(c)
A.q9()},
gaO(){return new A.ck(this.hu(),A.u(this).k("ck<ar<1,2>>"))},
hu(){var t=this
return function(){var s=0,r=1,q=[],p,o,n,m,l
return function $async$gaO(a,b,c){if(b===1){q.push(c)
s=r}for(;;)switch(s){case 0:p=t.gaj(),p=p.gE(p),o=A.u(t),n=o.y[1],o=o.k("ar<1,2>")
case 2:if(!p.t()){s=3
break}m=p.gA()
l=t.h(0,m)
s=4
return a.b=new A.ar(m,l==null?n.a(l):l,o),1
case 4:s=2
break
case 3:return 0
case 1:return a.c=q.at(-1),3}}}},
$iH:1}
A.ac.prototype={
gl(a){return this.b.length},
gdt(){var t=this.$keys
if(t==null){t=Object.keys(this.a)
this.$keys=t}return t},
v(a){if(typeof a!="string")return!1
if("__proto__"===a)return!1
return this.a.hasOwnProperty(a)},
h(a,b){if(!this.v(b))return null
return this.b[this.a[b]]},
aB(a,b){var t,s,r,q
this.$ti.k("~(1,2)").a(b)
t=this.gdt()
s=this.b
for(r=t.length,q=0;q<r;++q)b.$2(t[q],s[q])},
gaj(){return new A.eL(this.gdt(),this.$ti.k("eL<1>"))}}
A.eL.prototype={
gl(a){return this.a.length},
gE(a){var t=this.a
return new A.bS(t,t.length,this.$ti.k("bS<1>"))}}
A.bS.prototype={
gA(){var t=this.d
return t==null?this.$ti.c.a(t):t},
t(){var t=this,s=t.c
if(s>=t.b){t.d=null
return!1}t.d=t.a[s]
t.c=s+1
return!0},
$iR:1}
A.aB.prototype={
b_(){var t=this,s=t.$map
if(s==null){s=new A.cx(t.$ti.k("cx<1,2>"))
A.p7(t.a,s)
t.$map=s}return s},
v(a){return this.b_().v(a)},
h(a,b){return this.b_().h(0,b)},
aB(a,b){this.$ti.k("~(1,2)").a(b)
this.b_().aB(0,b)},
gaj(){var t=this.b_()
return new A.I(t,A.u(t).k("I<1>"))},
gl(a){return this.b_().a}}
A.dp.prototype={
i(a,b){A.u(this).c.a(b)
A.md()},
Z(a,b){A.md()},
bS(a){A.md()}}
A.aL.prototype={
gl(a){return this.b},
gE(a){var t,s=this,r=s.$keys
if(r==null){r=Object.keys(s.a)
s.$keys=r}t=r
return new A.bS(t,t.length,s.$ti.k("bS<1>"))},
q(a,b){if(typeof b!="string")return!1
if("__proto__"===b)return!1
return this.a.hasOwnProperty(b)},
aM(a){return A.bI(this,this.$ti.c)}}
A.F.prototype={
gl(a){return this.a.length},
gE(a){var t=this.a
return new A.bS(t,t.length,this.$ti.k("bS<1>"))},
b_(){var t,s,r,q,p=this,o=p.$map
if(o==null){o=new A.cx(p.$ti.k("cx<1,1>"))
for(t=p.a,s=t.length,r=0;r<t.length;t.length===s||(0,A.w)(t),++r){q=t[r]
o.j(0,q,q)}p.$map=o}return o},
q(a,b){return this.b_().v(b)},
aM(a){return A.bI(this,this.$ti.c)}}
A.ew.prototype={}
A.iW.prototype={
aK(a){var t,s,r=this,q=new RegExp(r.a).exec(a)
if(q==null)return null
t=Object.create(null)
s=r.b
if(s!==-1)t.arguments=q[s+1]
s=r.c
if(s!==-1)t.argumentsExpr=q[s+1]
s=r.d
if(s!==-1)t.expr=q[s+1]
s=r.e
if(s!==-1)t.method=q[s+1]
s=r.f
if(s!==-1)t.receiver=q[s+1]
return t}}
A.et.prototype={
u(a){return"Null check operator used on a null value"}}
A.fq.prototype={
u(a){var t,s=this,r="NoSuchMethodError: method not found: '",q=s.b
if(q==null)return"NoSuchMethodError: "+s.a
t=s.c
if(t==null)return r+q+"' ("+s.a+")"
return r+q+"' on '"+t+"' ("+s.a+")"}}
A.fV.prototype={
u(a){var t=this.a
return t.length===0?"Error":"Error: "+t}}
A.iS.prototype={
u(a){return"Throw of null ('"+(this.a===null?"null":"undefined")+"' from JavaScript)"}}
A.bZ.prototype={
u(a){var t=this.constructor,s=t==null?null:t.name
return"Closure '"+A.pg(s==null?"unknown":s)+"'"},
$icv:1,
ghT(){return this},
$C:"$1",
$R:1,
$D:null}
A.fa.prototype={$C:"$0",$R:0}
A.fb.prototype={$C:"$2",$R:2}
A.fT.prototype={}
A.fR.prototype={
u(a){var t=this.$static_name
if(t==null)return"Closure of unknown static method"
return"Closure '"+A.pg(t)+"'"}}
A.dk.prototype={
ag(a,b){if(b==null)return!1
if(this===b)return!0
if(!(b instanceof A.dk))return!1
return this.$_target===b.$_target&&this.a===b.a},
gX(a){return(A.lZ(this.a)^A.cg(this.$_target))>>>0},
u(a){return"Closure '"+this.$_name+"' of "+("Instance of '"+A.fM(this.a)+"'")}}
A.fP.prototype={
u(a){return"RuntimeError: "+this.a}}
A.aT.prototype={
gl(a){return this.a},
gaq(a){return this.a===0},
gai(a){return this.a!==0},
gaj(){return new A.I(this,A.u(this).k("I<1>"))},
gaO(){return new A.a9(this,A.u(this).k("a9<1,2>"))},
v(a){var t,s
if(typeof a=="string"){t=this.b
if(t==null)return!1
return t[a]!=null}else if(typeof a=="number"&&(a&0x3fffffff)===a){s=this.c
if(s==null)return!1
return s[a]!=null}else return this.hw(a)},
hw(a){var t=this.d
if(t==null)return!1
return this.b9(this.dl(t,a),a)>=0},
C(a,b){A.u(this).k("H<1,2>").a(b).aB(0,new A.i3(this))},
h(a,b){var t,s,r,q,p=null
if(typeof b=="string"){t=this.b
if(t==null)return p
s=t[b]
r=s==null?p:s.b
return r}else if(typeof b=="number"&&(b&0x3fffffff)===b){q=this.c
if(q==null)return p
s=q[b]
r=s==null?p:s.b
return r}else return this.hx(b)},
hx(a){var t,s,r=this.d
if(r==null)return null
t=this.dl(r,a)
s=this.b9(t,a)
if(s<0)return null
return t[s].b},
j(a,b,c){var t,s,r=this,q=A.u(r)
q.c.a(b)
q.y[1].a(c)
if(typeof b=="string"){t=r.b
r.cX(t==null?r.b=r.cg():t,b,c)}else if(typeof b=="number"&&(b&0x3fffffff)===b){s=r.c
r.cX(s==null?r.c=r.cg():s,b,c)}else r.hz(b,c)},
hz(a,b){var t,s,r,q,p=this,o=A.u(p)
o.c.a(a)
o.y[1].a(b)
t=p.d
if(t==null)t=p.d=p.cg()
s=p.bt(a)
r=t[s]
if(r==null)t[s]=[p.ci(a,b)]
else{q=p.b9(r,a)
if(q>=0)r[q].b=b
else r.push(p.ci(a,b))}},
am(a,b){var t,s,r=this,q=A.u(r)
q.c.a(a)
q.k("2()").a(b)
if(r.v(a)){t=r.h(0,a)
return t==null?q.y[1].a(t):t}s=b.$0()
r.j(0,a,s)
return s},
Z(a,b){var t=this
if(typeof b=="string")return t.dO(t.b,b)
else if(typeof b=="number"&&(b&0x3fffffff)===b)return t.dO(t.c,b)
else return t.hy(b)},
hy(a){var t,s,r,q,p=this,o=p.d
if(o==null)return null
t=p.bt(a)
s=o[t]
r=p.b9(s,a)
if(r<0)return null
q=s.splice(r,1)[0]
p.e0(q)
if(s.length===0)delete o[t]
return q.b},
W(a){var t=this
if(t.a>0){t.b=t.c=t.d=t.e=t.f=null
t.a=0
t.cf()}},
aB(a,b){var t,s,r=this
A.u(r).k("~(1,2)").a(b)
t=r.e
s=r.r
while(t!=null){b.$2(t.a,t.b)
if(s!==r.r)throw A.b(A.a5(r))
t=t.c}},
cX(a,b,c){var t,s=A.u(this)
s.c.a(b)
s.y[1].a(c)
t=a[b]
if(t==null)a[b]=this.ci(b,c)
else t.b=c},
dO(a,b){var t
if(a==null)return null
t=a[b]
if(t==null)return null
this.e0(t)
delete a[b]
return t.b},
cf(){this.r=this.r+1&1073741823},
ci(a,b){var t=this,s=A.u(t),r=new A.iL(s.c.a(a),s.y[1].a(b))
if(t.e==null)t.e=t.f=r
else{s=t.f
s.toString
r.d=s
t.f=s.c=r}++t.a
t.cf()
return r},
e0(a){var t=this,s=a.d,r=a.c
if(s==null)t.e=r
else s.c=r
if(r==null)t.f=s
else r.d=s;--t.a
t.cf()},
bt(a){return J.i(a)&1073741823},
dl(a,b){return a[this.bt(b)]},
b9(a,b){var t,s
if(a==null)return-1
t=a.length
for(s=0;s<t;++s)if(J.k(a[s].a,b))return s
return-1},
u(a){return A.iP(this)},
cg(){var t=Object.create(null)
t["<non-identifier-key>"]=t
delete t["<non-identifier-key>"]
return t},
$iiK:1}
A.i3.prototype={
$2(a,b){var t=this.a,s=A.u(t)
t.j(0,s.c.a(a),s.y[1].a(b))},
$S(){return A.u(this.a).k("~(1,2)")}}
A.iL.prototype={}
A.I.prototype={
gl(a){return this.a.a},
gaq(a){return this.a.a===0},
gE(a){var t=this.a
return new A.cM(t,t.r,t.e,this.$ti.k("cM<1>"))},
q(a,b){return this.a.v(b)}}
A.cM.prototype={
gA(){return this.d},
t(){var t,s=this,r=s.a
if(s.b!==r.r)throw A.b(A.a5(r))
t=s.c
if(t==null){s.d=null
return!1}else{s.d=t.a
s.c=t.c
return!0}},
$iR:1}
A.ba.prototype={
gl(a){return this.a.a},
gE(a){var t=this.a
return new A.cN(t,t.r,t.e,this.$ti.k("cN<1>"))}}
A.cN.prototype={
gA(){return this.d},
t(){var t,s=this,r=s.a
if(s.b!==r.r)throw A.b(A.a5(r))
t=s.c
if(t==null){s.d=null
return!1}else{s.d=t.b
s.c=t.c
return!0}},
$iR:1}
A.a9.prototype={
gl(a){return this.a.a},
gE(a){var t=this.a
return new A.cL(t,t.r,t.e,this.$ti.k("cL<1,2>"))}}
A.cL.prototype={
gA(){var t=this.d
t.toString
return t},
t(){var t,s=this,r=s.a
if(s.b!==r.r)throw A.b(A.a5(r))
t=s.c
if(t==null){s.d=null
return!1}else{s.d=new A.ar(t.a,t.b,s.$ti.k("ar<1,2>"))
s.c=t.c
return!0}},
$iR:1}
A.ec.prototype={
bt(a){return A.lZ(a)&1073741823},
b9(a,b){var t,s,r
if(a==null)return-1
t=a.length
for(s=0;s<t;++s){r=a[s].a
if(r==null?b==null:r===b)return s}return-1}}
A.cx.prototype={
bt(a){return A.ui(a)&1073741823},
b9(a,b){var t,s
if(a==null)return-1
t=a.length
for(s=0;s<t;++s)if(J.k(a[s].a,b))return s
return-1}}
A.lT.prototype={
$1(a){return this.a(a)},
$S:21}
A.lU.prototype={
$2(a,b){return this.a(a,b)},
$S:39}
A.lV.prototype={
$1(a){return this.a(A.aC(a))},
$S:97}
A.aI.prototype={
u(a){return this.dZ(!1)},
dZ(a){var t,s,r,q,p,o=this.fc(),n=this.bE(),m=(a?"Record ":"")+"("
for(t=o.length,s="",r=0;r<t;++r,s=", "){m+=s
q=o[r]
if(typeof q=="string")m=m+q+": "
if(!(r<n.length))return A.a(n,r)
p=n[r]
m=a?m+A.nN(p):m+A.E(p)}m+=")"
return m.charCodeAt(0)==0?m:m},
fc(){var t,s=this.$s
while($.k1.length<=s)B.a.i($.k1,null)
t=$.k1[s]
if(t==null){t=this.eW()
B.a.j($.k1,s,t)}return t},
eW(){var t,s,r,q=this.$r,p=q.indexOf("("),o=q.substring(1,p),n=q.substring(p),m=n==="()"?0:n.replace(/[^,]/g,"").length+1,l=u.K,k=J.nt(m,l)
for(t=0;t<m;++t)k[t]=t
if(o!==""){s=o.split(",")
t=s.length
for(r=m;t>0;){--r;--t
B.a.j(k,r,s[t])}}return A.D(k,l)}}
A.d2.prototype={
bE(){return[this.a,this.b]},
ag(a,b){if(b==null)return!1
return b instanceof A.d2&&this.$s===b.$s&&J.k(this.a,b.a)&&J.k(this.b,b.b)},
gX(a){return A.cf(this.$s,this.a,this.b,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d)}}
A.dL.prototype={
bE(){return[this.a,this.b,this.c]},
ag(a,b){var t=this
if(b==null)return!1
return b instanceof A.dL&&t.$s===b.$s&&J.k(t.a,b.a)&&J.k(t.b,b.b)&&J.k(t.c,b.c)},
gX(a){var t=this
return A.cf(t.$s,t.a,t.b,t.c,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d)}}
A.cj.prototype={
bE(){return this.a},
ag(a,b){if(b==null)return!1
return b instanceof A.cj&&this.$s===b.$s&&A.rc(this.a,b.a)},
gX(a){return A.cf(this.$s,A.qt(this.a),B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d)}}
A.ea.prototype={
u(a){return"RegExp/"+this.a+"/"+this.b.flags},
gft(){var t=this,s=t.c
if(s!=null)return s
s=t.b
return t.c=A.nz(t.a,s.multiline,!s.ignoreCase,s.unicode,s.dotAll,"g")},
cE(a){var t=this.b.exec(a)
if(t==null)return null
return new A.eN(t)},
cv(a,b,c){var t=b.length
if(c>t)throw A.b(A.ab(c,0,t,null,null))
return new A.fW(this,b,c)},
e2(a,b){return this.cv(0,b,0)},
dh(a,b){var t,s=this.gft()
if(s==null)s=A.mI(s)
s.lastIndex=b
t=s.exec(a)
if(t==null)return null
return new A.eN(t)},
$iiU:1,
$iqD:1}
A.eN.prototype={
ge9(){var t=this.b
return t.index+t[0].length},
$idE:1,
$iev:1}
A.fW.prototype={
gE(a){return new A.fX(this.a,this.b,this.c)}}
A.fX.prototype={
gA(){var t=this.d
return t==null?u.lu.a(t):t},
t(){var t,s,r,q,p,o,n=this,m=n.b
if(m==null)return!1
t=n.c
s=m.length
if(t<=s){r=n.a
q=r.dh(m,t)
if(q!=null){n.d=q
p=q.ge9()
if(q.b.index===p){t=!1
if(r.b.unicode){r=n.c
o=r+1
if(o<s){if(!(r>=0&&r<s))return A.a(m,r)
r=m.charCodeAt(r)
if(r>=55296&&r<=56319){if(!(o>=0))return A.a(m,o)
t=m.charCodeAt(o)
t=t>=56320&&t<=57343}}}p=(t?p+1:p)+1}n.c=p
return!0}}n.b=n.d=null
return!1},
$iR:1}
A.fS.prototype={$idE:1}
A.hh.prototype={
gE(a){return new A.hi(this.a,this.b,this.c)}}
A.hi.prototype={
t(){var t,s,r=this,q=r.c,p=r.b,o=p.length,n=r.a,m=n.length
if(q+o>m){r.d=null
return!1}t=n.indexOf(p,q)
if(t<0){r.c=m+1
r.d=null
return!1}s=t+o
r.d=new A.fS(t,p)
r.c=s===r.c?s+1:s
return!0},
gA(){var t=this.d
t.toString
return t},
$iR:1}
A.fZ.prototype={
ah(){var t=this.b
if(t===this)throw A.b(A.i6(this.a))
return t}}
A.cO.prototype={
gar(a){return B.pI},
bM(a,b,c){A.f5(a,b,c)
return c==null?new Uint8Array(a,b):new Uint8Array(a,b,c)},
e5(a){return this.bM(a,0,null)},
e4(a,b,c){A.f5(a,b,c)
if(c==null)c=B.c.D(a.byteLength-b,2)
return new Uint16Array(a,b,c)},
bL(a,b,c){A.f5(a,b,c)
return c==null?new DataView(a,b):new DataView(a,b,c)},
e3(a){return this.bL(a,0,null)},
$iaf:1,
$icO:1}
A.ep.prototype={
gan(a){if(((a.$flags|0)&2)!==0)return new A.kj(a.buffer)
else return a.buffer},
fo(a,b,c,d){var t=A.ab(b,0,c,d,null)
throw A.b(t)},
d4(a,b,c,d){if(b>>>0!==b||b>c)this.fo(a,b,c,d)}}
A.kj.prototype={
bM(a,b,c){var t=A.qs(this.a,b,c)
t.$flags=3
return t},
e5(a){return this.bM(0,0,null)},
e4(a,b,c){var t=A.qr(this.a,b,c)
t.$flags=3
return t},
bL(a,b,c){var t=A.qq(this.a,b,c)
t.$flags=3
return t},
e3(a){return this.bL(0,0,null)}}
A.eo.prototype={
gar(a){return B.pJ},
$iaf:1,
$inf:1}
A.bb.prototype={
gl(a){return a.length},
$ib6:1,
$icw:1}
A.bu.prototype={
j(a,b,c){A.A(c)
a.$flags&2&&A.q(a)
A.hp(b,a,a.length)
a[b]=c},
aC(a,b,c,d,e){var t,s,r,q
u.fm.a(d)
a.$flags&2&&A.q(a,5)
if(u.bD.b(d)){t=a.length
this.d4(a,b,t,"start")
this.d4(a,c,t,"end")
if(b>c)A.d(A.ab(b,0,c,null,null))
s=c-b
if(e<0)A.d(A.au(e,null))
r=d.length
if(r-e<s)A.d(A.mm("Not enough elements"))
q=e!==0||r!==s?d.subarray(e,e+s):d
a.set(q,b)
return}this.ex(a,b,c,d,e)},
aH(a,b,c,d){return this.aC(a,b,c,d,0)},
$iC:1,
$il:1,
$ir:1}
A.fI.prototype={
gar(a){return B.pK},
h(a,b){A.hp(b,a,a.length)
return a[b]},
$iaf:1}
A.eq.prototype={
gar(a){return B.pM},
h(a,b){A.hp(b,a,a.length)
return a[b]},
$iaf:1,
$imn:1}
A.fJ.prototype={
gar(a){return B.pN},
h(a,b){A.hp(b,a,a.length)
return a[b]},
$iaf:1,
$imo:1}
A.bL.prototype={
gar(a){return B.pO},
gl(a){return a.length},
h(a,b){A.hp(b,a,a.length)
return a[b]},
a0(a){var t
if(((a.$flags|0)&2)!==0)return a
t=new Uint8Array(a.buffer,a.byteOffset,a.length)
t.$flags=3
return t},
aT(a,b,c){return new Uint8Array(a.subarray(b,A.tc(b,c,a.length)))},
$iaf:1,
$ibL:1,
$ib0:1}
A.eP.prototype={}
A.eQ.prototype={}
A.bc.prototype={
k(a){return A.f0(v.typeUniverse,this,a)},
ad(a){return A.oi(v.typeUniverse,this,a)}}
A.h8.prototype={}
A.hk.prototype={
u(a){return A.aJ(this.a,null)}}
A.h4.prototype={
u(a){return this.a}}
A.dO.prototype={}
A.d4.prototype={
gA(){var t=this.b
return t==null?this.$ti.c.a(t):t},
fY(a,b){var t,s,r
a=A.A(a)
b=b
t=this.a
for(;;)try{s=t(this,a,b)
return s}catch(r){b=r
a=1}},
t(){var t,s,r,q,p=this,o=null,n=0
for(;;){t=p.d
if(t!=null)try{if(t.t()){p.b=t.gA()
return!0}else p.d=null}catch(s){o=s
n=1
p.d=null}r=p.fY(n,o)
if(1===r)return!0
if(0===r){p.b=null
q=p.e
if(q==null||q.length===0){p.a=A.oc
return!1}if(0>=q.length)return A.a(q,-1)
p.a=q.pop()
n=0
o=null
continue}if(2===r){n=0
o=null
continue}if(3===r){o=p.c
p.c=null
q=p.e
if(q==null||q.length===0){p.b=null
p.a=A.oc
throw o
return!1}if(0>=q.length)return A.a(q,-1)
p.a=q.pop()
n=1
continue}throw A.b(A.mm("sync*"))}return!1},
hV(a){var t,s,r=this
if(a instanceof A.ck){t=a.a()
s=r.e
if(s==null)s=r.e=[]
B.a.i(s,r.a)
r.a=t
return 2}else{r.d=J.at(a)
return 2}},
$iR:1}
A.ck.prototype={
gE(a){return new A.d4(this.a(),this.$ti.k("d4<1>"))}}
A.bd.prototype={
fu(){return new A.bd(A.u(this).k("bd<1>"))},
gE(a){var t=this,s=new A.bT(t,t.r,A.u(t).k("bT<1>"))
s.c=t.e
return s},
gl(a){return this.a},
q(a,b){var t,s
if(typeof b=="string"&&b!=="__proto__"){t=this.b
if(t==null)return!1
return u.U.a(t[b])!=null}else if(typeof b=="number"&&(b&1073741823)===b){s=this.c
if(s==null)return!1
return u.U.a(s[b])!=null}else return this.eX(b)},
eX(a){var t=this.d
if(t==null)return!1
return this.c9(t[this.c3(a)],a)>=0},
i(a,b){var t,s,r=this
A.u(r).c.a(b)
if(typeof b=="string"&&b!=="__proto__"){t=r.b
return r.d5(t==null?r.b=A.mw():t,b)}else if(typeof b=="number"&&(b&1073741823)===b){s=r.c
return r.d5(s==null?r.c=A.mw():s,b)}else return r.bf(b)},
bf(a){var t,s,r,q=this
A.u(q).c.a(a)
t=q.d
if(t==null)t=q.d=A.mw()
s=q.c3(a)
r=t[s]
if(r==null)t[s]=[q.c2(a)]
else{if(q.c9(r,a)>=0)return!1
r.push(q.c2(a))}return!0},
Z(a,b){var t=this
if(typeof b=="string"&&b!=="__proto__")return t.d6(t.b,b)
else if(typeof b=="number"&&(b&1073741823)===b)return t.d6(t.c,b)
else return t.fV(b)},
fV(a){var t,s,r,q,p=this,o=p.d
if(o==null)return!1
t=p.c3(a)
s=o[t]
r=p.c9(s,a)
if(r<0)return!1
q=s.splice(r,1)[0]
if(0===s.length)delete o[t]
p.d7(q)
return!0},
W(a){var t=this
if(t.a>0){t.b=t.c=t.d=t.e=t.f=null
t.a=0
t.c1()}},
d5(a,b){A.u(this).c.a(b)
if(u.U.a(a[b])!=null)return!1
a[b]=this.c2(b)
return!0},
d6(a,b){var t
if(a==null)return!1
t=u.U.a(a[b])
if(t==null)return!1
this.d7(t)
delete a[b]
return!0},
c1(){this.r=this.r+1&1073741823},
c2(a){var t,s=this,r=new A.hc(A.u(s).c.a(a))
if(s.e==null)s.e=s.f=r
else{t=s.f
t.toString
r.c=t
s.f=t.b=r}++s.a
s.c1()
return r},
d7(a){var t=this,s=a.c,r=a.b
if(s==null)t.e=r
else s.b=r
if(r==null)t.f=s
else r.c=s;--t.a
t.c1()},
c3(a){return J.i(a)&1073741823},
c9(a,b){var t,s
if(a==null)return-1
t=a.length
for(s=0;s<t;++s)if(J.k(a[s].a,b))return s
return-1},
$inG:1}
A.hc.prototype={}
A.bT.prototype={
gA(){var t=this.d
return t==null?this.$ti.c.a(t):t},
t(){var t=this,s=t.c,r=t.a
if(t.b!==r.r)throw A.b(A.a5(r))
else if(s==null){t.d=null
return!1}else{t.d=t.$ti.k("1?").a(s.a)
t.c=s.b
return!0}},
$iR:1}
A.iM.prototype={
$2(a,b){this.a.j(0,this.b.a(a),this.c.a(b))},
$S:42}
A.J.prototype={
gE(a){return new A.aH(a,this.gl(a),A.ak(a).k("aH<J.E>"))},
a1(a,b){return this.h(a,b)},
gai(a){return this.gl(a)!==0},
gY(a){if(this.gl(a)===0)throw A.b(A.bj())
return this.h(a,0)},
gK(a){if(this.gl(a)===0)throw A.b(A.bj())
return this.h(a,this.gl(a)-1)},
ae(a,b){var t,s
A.ak(a).k("o(J.E)").a(b)
t=this.gl(a)
for(s=0;s<t;++s){if(!b.$1(this.h(a,s)))return!1
if(t!==this.gl(a))throw A.b(A.a5(a))}return!0},
J(a,b){var t,s
A.ak(a).k("o(J.E)").a(b)
t=this.gl(a)
for(s=0;s<t;++s){if(b.$1(this.h(a,s)))return!0
if(t!==this.gl(a))throw A.b(A.a5(a))}return!1},
cR(a,b){var t=A.ak(a)
return new A.a3(a,t.k("o(J.E)").a(b),t.k("a3<J.E>"))},
bu(a,b,c){var t=A.ak(a)
return new A.X(a,t.ad(c).k("1(J.E)").a(b),t.k("@<J.E>").ad(c).k("X<1,2>"))},
bY(a,b){return A.bw(a,b,null,A.ak(a).k("J.E"))},
eh(a,b){return A.bw(a,0,A.lP(b,"count",u.S),A.ak(a).k("J.E"))},
i(a,b){var t
A.ak(a).k("J.E").a(b)
t=this.gl(a)
this.sl(a,t+1)
this.j(a,t,b)},
ac(a,b){var t,s=A.ak(a)
s.k("e(J.E,J.E)?").a(b)
t=b==null?A.ug():b
A.fQ(a,0,this.gl(a)-1,t,s.k("J.E"))},
cD(a,b,c,d){var t,s,r=A.ak(a)
r.k("J.E?").a(d)
t=d==null?r.k("J.E").a(d):d
A.bO(b,c,this.gl(a))
for(s=b;s<c;++s)this.j(a,s,t)},
aC(a,b,c,d,e){var t,s,r
A.ak(a).k("l<J.E>").a(d)
A.bO(b,c,this.gl(a))
t=c-b
if(t===0)return
A.bN(e,"skipCount")
s=J.am(d)
if(e+t>s.gl(d))throw A.b(A.nr())
if(e<b)for(r=t-1;r>=0;--r)this.j(a,b+r,s.h(d,e+r))
else for(r=0;r<t;++r)this.j(a,b+r,s.h(d,e+r))},
u(a){return A.i1(a,"[","]")},
$iC:1,
$il:1,
$ir:1}
A.S.prototype={
aB(a,b){var t,s,r,q=A.u(this)
q.k("~(S.K,S.V)").a(b)
for(t=this.gaj(),t=t.gE(t),q=q.k("S.V");t.t();){s=t.gA()
r=this.h(0,s)
b.$2(s,r==null?q.a(r):r)}},
en(a,b,c){var t,s=this,r=A.u(s)
r.k("S.K").a(a)
r.k("S.V(S.V)").a(b)
r.k("S.V()?").a(c)
if(s.v(a)){t=s.h(0,a)
r=b.$1(t==null?r.k("S.V").a(t):t)
s.j(0,a,r)
return r}if(c!=null){r=c.$0()
s.j(0,a,r)
return r}throw A.b(A.cq(a,"key","Key not in map."))},
gaO(){return this.gaj().bu(0,new A.iO(this),A.u(this).k("ar<S.K,S.V>"))},
v(a){return this.gaj().q(0,a)},
gl(a){var t=this.gaj()
return t.gl(t)},
gaq(a){var t=this.gaj()
return t.gaq(t)},
gai(a){var t=this.gaj()
return!t.gaq(t)},
u(a){return A.iP(this)},
$iH:1}
A.iO.prototype={
$1(a){var t=this.a,s=A.u(t)
s.k("S.K").a(a)
t=t.h(0,a)
if(t==null)t=s.k("S.V").a(t)
return new A.ar(a,t,s.k("ar<S.K,S.V>"))},
$S(){return A.u(this.a).k("ar<S.K,S.V>(S.K)")}}
A.iQ.prototype={
$2(a,b){var t,s=this.a
if(!s.a)this.b.a+=", "
s.a=!1
s=this.b
t=A.E(a)
s.a=(s.a+=t)+": "
t=A.E(b)
s.a+=t},
$S:18}
A.f1.prototype={
j(a,b,c){var t=this.$ti
t.c.a(b)
t.y[1].a(c)
throw A.b(A.aO("Cannot modify unmodifiable map"))}}
A.dD.prototype={
h(a,b){return this.a.h(0,b)},
j(a,b,c){var t=this.$ti
this.a.j(0,t.c.a(b),t.y[1].a(c))},
v(a){return this.a.v(a)},
aB(a,b){this.a.aB(0,this.$ti.k("~(1,2)").a(b))},
gaq(a){return this.a.a===0},
gai(a){return this.a.a!==0},
gl(a){return this.a.a},
gaj(){var t=this.a
return new A.I(t,A.u(t).k("I<1>"))},
u(a){return A.iP(this.a)},
gaO(){var t=this.a
return new A.a9(t,A.u(t).k("a9<1,2>"))},
$iH:1}
A.eB.prototype={}
A.b_.prototype={
C(a,b){var t
for(t=J.at(A.u(this).k("l<1>").a(b));t.t();)this.i(0,t.gA())},
bS(a){var t
for(t=J.at(a);t.t();)this.Z(0,t.gA())},
eg(a){var t,s,r,q=this.aM(0)
for(t=A.eM(a,a.r,A.u(a).c),s=t.$ti.c;t.t();){r=t.d
q.Z(0,r==null?s.a(r):r)}this.bS(q)},
hn(a){var t,s,r
for(t=A.eM(a,a.r,A.u(a).c),s=t.$ti.c;t.t();){r=t.d
if(!this.q(0,r==null?s.a(r):r))return!1}return!0},
u(a){return A.i1(this,"{","}")},
J(a,b){var t
A.u(this).k("o(1)").a(b)
for(t=this.gE(this);t.t();)if(b.$1(t.gA()))return!0
return!1},
$iC:1,
$il:1,
$ibv:1}
A.eU.prototype={
aM(a){var t=this.fu()
t.C(0,this)
return t}}
A.hl.prototype={
i(a,b){this.$ti.c.a(b)
return A.mA()},
bS(a){return A.mA()},
Z(a,b){return A.mA()}}
A.eC.prototype={
q(a,b){return this.a.q(0,b)},
gl(a){return this.a.a},
gE(a){var t=this.a
return A.eM(t,t.r,A.u(t).c)},
aM(a){return this.a.aM(0)}}
A.bW.prototype={
sav(a){this.b=this.$ti.k("bW.1?").a(a)},
saA(a){this.c=this.$ti.k("bW.1?").a(a)}}
A.aA.prototype={}
A.be.prototype={
cr(a){var t,s,r,q,p,o,n,m,l,k,j,i,h=this,g=null
h.$ti.k("be.K").a(a)
t=h.d
if(t==null){h.e.$2(a,a)
return-1}s=h.e
for(r=g,q=t,p=r,o=p,n=o,m=n;;){r=s.$2(q.a,a)
if(r>0){l=q.b
if(l==null)break
r=s.$2(l.a,a)
if(r>0){q.sav(l.c)
l.saA(q)
k=l.b
if(k==null){q=l
break}q=l
l=k}if(m==null)n=q
else m.sav(q)
m=q
q=l}else{if(r<0){j=q.c
if(j==null)break
r=s.$2(j.a,a)
if(r<0){q.saA(j.b)
j.sav(q)
i=j.c
if(i==null){q=j
break}q=j
j=i}if(o==null)p=q
else o.saA(q)}else break
o=q
q=j}}if(o!=null){o.saA(q.b)
q.sav(p)}if(m!=null){m.sav(q.c)
q.saA(n)}if(h.d!==q){h.d=q;++h.c}return r},
h5(a){var t,s,r
this.$ti.k("be.1").a(a)
for(t=a,s=0;;t=r,s=1){r=t.b
if(r!=null){t.sav(r.c)
r.saA(t)}else break}this.c+=s
return t},
h4(a){var t,s,r
this.$ti.k("be.1").a(a)
for(t=a,s=0;;t=r,s=1){r=t.c
if(r!=null){t.saA(r.b)
r.sav(t)}else break}this.c+=s
return t},
dP(){var t,s=this,r=s.d,q=r.b,p=r.c
if(q==null)s.d=p
else if(p==null)s.d=q
else{t=s.h4(q)
t.saA(p)
s.d=t}--s.a;++s.b},
ct(a){if(!this.$ti.k("be.K").b(a))return null
if(this.cr(a)===0)return this.d
return null}}
A.bA.prototype={
gA(){var t=this.b
if(t.length===0){this.$ti.k("bA.T").a(null)
return null}return this.$ti.y[1].a(B.a.gK(t)).a},
fT(a){var t,s,r,q=this
q.$ti.k("bA.K").a(a)
t=q.b
B.a.W(t)
s=q.a
if(s.cr(a)===0){r=s.d
r.toString
B.a.i(t,r)
q.d=s.c
return}throw A.b(A.a5(q))},
t(){var t,s,r=this,q=r.c,p=r.a,o=p.b
if(q!==o){if(q==null){r.c=o
t=p.d
for(q=r.b;t!=null;){B.a.i(q,t)
t=t.b}return q.length!==0}throw A.b(A.a5(p))}q=r.b
if(q.length===0)return!1
if(r.d!==p.c)r.fT(B.a.gK(q).a)
t=B.a.gK(q)
s=t.c
if(s!=null){while(s!=null){B.a.i(q,s)
s=s.b}return!0}if(0>=q.length)return A.a(q,-1)
q.pop()
for(;;){if(!(q.length!==0&&B.a.gK(q).c===t))break
if(0>=q.length)return A.a(q,-1)
t=q.pop()}return q.length!==0},
$iR:1}
A.eV.prototype={}
A.ey.prototype={
gE(a){var t=this.$ti
return new A.eV(this,A.h([],t.k("n<aA<1>>")),this.c,t.k("eV<1,aA<1>>"))},
gl(a){return this.a},
gY(a){var t,s=this.d
if(s==null)throw A.b(A.bj())
t=this.h5(s)
this.d=t
return t.a},
q(a,b){return this.ct(b)!=null},
i(a,b){return this.bf(this.$ti.c.a(b))},
bf(a){var t,s,r=this,q=r.$ti
q.c.a(a)
t=r.cr(a)
if(t===0)return!1
q=q.k("be.1").a(new A.aA(a,q.k("aA<1>")))
s=r.d
if(s!=null)if(t<0){q.sav(s)
q.saA(s.c)
s.saA(null)}else{q.saA(s)
q.sav(s.b)
s.sav(null)}++r.b;++r.a
r.d=q
return!0},
Z(a,b){if(this.ct(b)==null)return!1
this.dP()
return!0},
C(a,b){var t
this.$ti.k("l<1>").a(b)
for(t=b.gE(b);t.t();)this.bf(t.gA())},
bS(a){var t
for(t=J.at(a);t.t();)if(this.ct(t.gA())!=null)this.dP()},
d9(a,b){var t,s,r,q,p,o=this.$ti
A.uf(b,o.ad(b).k("bW<2,1>"),"Node","_copyNode")
b.a(a)
o=o.k("aA<1>")
t=new A.aA(a.a,o)
for(s=t;;){r=a.b
q=a.c
if(r!=null)if(q!=null)s.sav(this.d9(r,b))
else{p=new A.aA(r.a,o)
s.sav(p)
s=p
a=r
continue}else if(q==null)break
p=new A.aA(q.a,o)
s.saA(p)
s=p
a=q}return t},
aM(a){var t=this,s=t.$ti,r=A.nR(t.e,t.f,s.c),q=t.d
if(q!=null){r.sfZ(t.d9(q,s.k("aA<1>")))
r.a=t.a}return r},
u(a){return A.i1(this,"{","}")},
sfZ(a){this.d=this.$ti.k("aA<1>?").a(a)},
$iC:1,
$ibv:1}
A.eW.prototype={}
A.eX.prototype={}
A.dP.prototype={}
A.f2.prototype={}
A.ha.prototype={
h(a,b){var t,s=this.b
if(s==null)return this.c.h(0,b)
else if(typeof b!="string")return null
else{t=s[b]
return typeof t=="undefined"?this.fG(b):t}},
gl(a){return this.b==null?this.c.a:this.bj().length},
gaq(a){return this.gl(0)===0},
gai(a){return this.gl(0)>0},
gaj(){if(this.b==null){var t=this.c
return new A.I(t,A.u(t).k("I<1>"))}return new A.hb(this)},
j(a,b,c){var t,s,r=this
A.aC(b)
if(r.b==null)r.c.j(0,b,c)
else if(r.v(b)){t=r.b
t[b]=c
s=r.a
if(s==null?t!=null:s!==t)s[b]=null}else r.hc().j(0,b,c)},
v(a){if(this.b==null)return this.c.v(a)
if(typeof a!="string")return!1
return Object.prototype.hasOwnProperty.call(this.a,a)},
aB(a,b){var t,s,r,q,p=this
u.lc.a(b)
if(p.b==null)return p.c.aB(0,b)
t=p.bj()
for(s=0;s<t.length;++s){r=t[s]
q=p.b[r]
if(typeof q=="undefined"){q=A.lu(p.a[r])
p.b[r]=q}b.$2(r,q)
if(t!==p.c)throw A.b(A.a5(p))}},
bj(){var t=u.mi.a(this.c)
if(t==null)t=this.c=A.h(Object.keys(this.a),u.s)
return t},
hc(){var t,s,r,q,p,o=this
if(o.b==null)return o.c
t=A.m(u.N,u.z)
s=o.bj()
for(r=0;q=s.length,r<q;++r){p=s[r]
t.j(0,p,o.h(0,p))}if(q===0)B.a.i(s,"")
else B.a.W(s)
o.a=o.b=null
return o.c=t},
fG(a){var t
if(!Object.prototype.hasOwnProperty.call(this.a,a))return null
t=A.lu(this.a[a])
return this.b[a]=t}}
A.hb.prototype={
gl(a){return this.a.gl(0)},
a1(a,b){var t=this.a
if(t.b==null)t=t.gaj().a1(0,b)
else{t=t.bj()
if(!(b>=0&&b<t.length))return A.a(t,b)
t=t[b]}return t},
gE(a){var t=this.a
if(t.b==null){t=t.gaj()
t=t.gE(t)}else{t=t.bj()
t=new J.cr(t,t.length,A.N(t).k("cr<1>"))}return t},
q(a,b){return this.a.v(b)}}
A.kh.prototype={
b1(a){var t,s,r,q
u.L.a(a)
t=a.length
s=A.bO(0,null,t)
for(r=0;r<s;++r){if(!(r<t))return A.a(a,r)
q=a[r]
if((q&4294967040)!==0){if(!this.a)throw A.b(A.e4("Invalid value in input: "+q,null,null))
return this.eY(a,0,s)}}return A.ai(a,0,s)},
eY(a,b,c){var t,s,r,q
u.L.a(a)
for(t=a.length,s=b,r="";s<c;++s){if(!(s<t))return A.a(a,s)
q=a[s]
r+=A.L((q&4294967040)!==0?65533:q)}return r.charCodeAt(0)==0?r:r}}
A.dZ.prototype={
gbP(){return B.cS}}
A.hv.prototype={
b1(a){var t
u.L.a(a)
t=a.length
if(t===0)return""
t=new A.jc("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/").hs(a,0,t,!0)
t.toString
return A.ai(t,0,null)}}
A.jc.prototype={
hs(a,b,c,d){var t,s,r,q,p
u.L.a(a)
t=this.a
s=(t&3)+(c-b)
r=B.c.D(s,3)
q=r*4
if(s-r*3>0)q+=4
p=new Uint8Array(q)
this.a=A.qK(this.b,a,b,c,!0,p,0,t)
if(q>0)return p
return null}}
A.aX.prototype={}
A.fd.prototype={}
A.ff.prototype={}
A.fi.prototype={
u(a){return this.a}}
A.fh.prototype={
c4(a,b,c){var t,s,r,q,p,o,n,m=null
for(t=a.length,s=this.a,r=s.e,q=s.d,s=s.c,p=b,o=m;p<c;++p){if(!(p<t))return A.a(a,p)
switch(a[p]){case"&":n="&amp;"
break
case'"':n=s?"&quot;":m
break
case"'":n=q?"&#39;":m
break
case"<":n="&lt;"
break
case">":n="&gt;"
break
case"/":n=r?"&#47;":m
break
default:n=m}if(n!=null){if(o==null)o=new A.a_("")
if(p>b)o.a+=B.e.ak(a,b,p)
o.a+=n
b=p+1}}if(o==null)return m
if(c>b){t=B.e.ak(a,b,c)
o.a+=t}t=o.a
return t.charCodeAt(0)==0?t:t}}
A.ed.prototype={
u(a){var t=A.fg(this.a)
return(this.b!=null?"Converting object to an encodable object failed:":"Converting object did not return an encodable object:")+" "+t}}
A.fs.prototype={
u(a){return"Cyclic error in JSON stringify"}}
A.fr.prototype={
hq(a,b){var t=A.tO(a,this.ghr().a)
return t},
e8(a,b){var t=A.r3(a,this.gbP().b,null)
return t},
gbP(){return B.km},
ghr(){return B.kl}}
A.i5.prototype={}
A.i4.prototype={}
A.jI.prototype={
eq(a){var t,s,r,q,p,o,n=a.length
for(t=this.c,s=0,r=0;r<n;++r){q=a.charCodeAt(r)
if(q>92){if(q>=55296){p=q&64512
if(p===55296){o=r+1
o=!(o<n&&(a.charCodeAt(o)&64512)===56320)}else o=!1
if(!o)if(p===56320){p=r-1
p=!(p>=0&&(a.charCodeAt(p)&64512)===55296)}else p=!1
else p=!0
if(p){if(r>s)t.a+=B.e.ak(a,s,r)
s=r+1
p=A.L(92)
t.a+=p
p=A.L(117)
t.a+=p
p=A.L(100)
t.a+=p
p=q>>>8&15
p=A.L(p<10?48+p:87+p)
t.a+=p
p=q>>>4&15
p=A.L(p<10?48+p:87+p)
t.a+=p
p=q&15
p=A.L(p<10?48+p:87+p)
t.a+=p}}continue}if(q<32){if(r>s)t.a+=B.e.ak(a,s,r)
s=r+1
p=A.L(92)
t.a+=p
switch(q){case 8:p=A.L(98)
t.a+=p
break
case 9:p=A.L(116)
t.a+=p
break
case 10:p=A.L(110)
t.a+=p
break
case 12:p=A.L(102)
t.a+=p
break
case 13:p=A.L(114)
t.a+=p
break
default:p=A.L(117)
t.a+=p
p=A.L(48)
t.a=(t.a+=p)+p
p=q>>>4&15
p=A.L(p<10?48+p:87+p)
t.a+=p
p=q&15
p=A.L(p<10?48+p:87+p)
t.a+=p
break}}else if(q===34||q===92){if(r>s)t.a+=B.e.ak(a,s,r)
s=r+1
p=A.L(92)
t.a+=p
p=A.L(q)
t.a+=p}}if(s===0)t.a+=a
else if(s<n)t.a+=B.e.ak(a,s,n)},
c0(a){var t,s,r,q
for(t=this.a,s=t.length,r=0;r<s;++r){q=t[r]
if(a==null?q==null:a===q)throw A.b(new A.fs(a,null))}B.a.i(t,a)},
bU(a){var t,s,r,q,p=this
if(p.ep(a))return
p.c0(a)
try{t=p.b.$1(a)
if(!p.ep(t)){r=A.nA(a,null,p.gdG())
throw A.b(r)}r=p.a
if(0>=r.length)return A.a(r,-1)
r.pop()}catch(q){s=A.a4(q)
r=A.nA(a,s,p.gdG())
throw A.b(r)}},
ep(a){var t,s,r=this
if(typeof a=="number"){if(!isFinite(a))return!1
r.c.a+=B.j.u(a)
return!0}else if(a===!0){r.c.a+="true"
return!0}else if(a===!1){r.c.a+="false"
return!0}else if(a==null){r.c.a+="null"
return!0}else if(typeof a=="string"){t=r.c
t.a+='"'
r.eq(a)
t.a+='"'
return!0}else if(u.gs.b(a)){r.c0(a)
r.hR(a)
t=r.a
if(0>=t.length)return A.a(t,-1)
t.pop()
return!0}else if(u.av.b(a)){r.c0(a)
s=r.hS(a)
t=r.a
if(0>=t.length)return A.a(t,-1)
t.pop()
return s}else return!1},
hR(a){var t,s,r=this.c
r.a+="["
t=J.am(a)
if(t.gai(a)){this.bU(t.h(a,0))
for(s=1;s<t.gl(a);++s){r.a+=","
this.bU(t.h(a,s))}}r.a+="]"},
hS(a){var t,s,r,q,p,o,n=this,m={}
if(a.gaq(a)){n.c.a+="{}"
return!0}t=a.gl(a)*2
s=A.bJ(t,null,!1,u.X)
r=m.a=0
m.b=!0
a.aB(0,new A.jJ(m,s))
if(!m.b)return!1
q=n.c
q.a+="{"
for(p='"';r<t;r+=2,p=',"'){q.a+=p
n.eq(A.aC(s[r]))
q.a+='":'
o=r+1
if(!(o<t))return A.a(s,o)
n.bU(s[o])}q.a+="}"
return!0}}
A.jJ.prototype={
$2(a,b){var t,s
if(typeof a!="string")this.a.b=!1
t=this.b
s=this.a
B.a.j(t,s.a++,a)
B.a.j(t,s.a++,b)},
$S:18}
A.jH.prototype={
gdG(){var t=this.c.a
return t.charCodeAt(0)==0?t:t}}
A.ft.prototype={
hp(a){var t
u.L.a(a)
t=B.kn.b1(a)
return t}}
A.i7.prototype={}
A.iY.prototype={
b1(a){var t,s,r,q,p
A.aC(a)
t=a.length
s=A.bO(0,null,t)
if(s===0)return new Uint8Array(0)
r=new Uint8Array(s*3)
q=new A.kk(r)
if(q.fd(a,0,s)!==s){p=s-1
if(!(p>=0&&p<t))return A.a(a,p)
q.cu()}return B.f.aT(r,0,q.b)}}
A.kk.prototype={
cu(){var t,s=this,r=s.c,q=s.b,p=s.b=q+1
r.$flags&2&&A.q(r)
t=r.length
if(!(q<t))return A.a(r,q)
r[q]=239
q=s.b=p+1
if(!(p<t))return A.a(r,p)
r[p]=191
s.b=q+1
if(!(q<t))return A.a(r,q)
r[q]=189},
hh(a,b){var t,s,r,q,p,o=this
if((b&64512)===56320){t=65536+((a&1023)<<10)|b&1023
s=o.c
r=o.b
q=o.b=r+1
s.$flags&2&&A.q(s)
p=s.length
if(!(r<p))return A.a(s,r)
s[r]=t>>>18|240
r=o.b=q+1
if(!(q<p))return A.a(s,q)
s[q]=t>>>12&63|128
q=o.b=r+1
if(!(r<p))return A.a(s,r)
s[r]=t>>>6&63|128
o.b=q+1
if(!(q<p))return A.a(s,q)
s[q]=t&63|128
return!0}else{o.cu()
return!1}},
fd(a,b,c){var t,s,r,q,p,o,n,m,l=this
if(b!==c){t=c-1
if(!(t>=0&&t<a.length))return A.a(a,t)
t=(a.charCodeAt(t)&64512)===55296}else t=!1
if(t)--c
for(t=l.c,s=t.$flags|0,r=t.length,q=a.length,p=b;p<c;++p){if(!(p<q))return A.a(a,p)
o=a.charCodeAt(p)
if(o<=127){n=l.b
if(n>=r)break
l.b=n+1
s&2&&A.q(t)
t[n]=o}else{n=o&64512
if(n===55296){if(l.b+4>r)break
n=p+1
if(!(n<q))return A.a(a,n)
if(l.hh(o,a.charCodeAt(n)))p=n}else if(n===56320){if(l.b+3>r)break
l.cu()}else if(o<=2047){n=l.b
m=n+1
if(m>=r)break
l.b=m
s&2&&A.q(t)
if(!(n<r))return A.a(t,n)
t[n]=o>>>6|192
l.b=m+1
t[m]=o&63|128}else{n=l.b
if(n+2>=r)break
m=l.b=n+1
s&2&&A.q(t)
if(!(n<r))return A.a(t,n)
t[n]=o>>>12|224
n=l.b=m+1
if(!(m<r))return A.a(t,m)
t[m]=o>>>6&63|128
l.b=n+1
if(!(n<r))return A.a(t,n)
t[n]=o&63|128}}}return p}}
A.a7.prototype={
aN(a){var t,s,r=this,q=r.c
if(q===0)return r
t=!r.a
s=r.b
q=A.ay(q,s)
return new A.a7(q===0?!1:t,s,q)},
f3(a){var t,s,r,q,p,o,n,m=this.c
if(m===0)return $.aQ()
t=m+a
s=this.b
r=new Uint16Array(t)
for(q=m-1,p=s.length;q>=0;--q){o=q+a
if(!(q<p))return A.a(s,q)
n=s[q]
if(!(o>=0&&o<t))return A.a(r,o)
r[o]=n}p=this.a
o=A.ay(t,r)
return new A.a7(o===0?!1:p,r,o)},
f4(a){var t,s,r,q,p,o,n,m,l=this,k=l.c
if(k===0)return $.aQ()
t=k-a
if(t<=0)return l.a?$.n0():$.aQ()
s=l.b
r=new Uint16Array(t)
for(q=s.length,p=a;p<k;++p){o=p-a
if(!(p>=0&&p<q))return A.a(s,p)
n=s[p]
if(!(o<t))return A.a(r,o)
r[o]=n}o=l.a
n=A.ay(t,r)
m=new A.a7(n===0?!1:o,r,n)
if(o)for(p=0;p<a;++p){if(!(p<q))return A.a(s,p)
if(s[p]!==0)return m.aS(0,$.dh())}return m},
a_(a,b){var t,s,r,q,p,o=this
if(b<0)throw A.b(A.au("shift-amount must be posititve "+b,null))
t=o.c
if(t===0)return o
s=B.c.D(b,16)
if(B.c.L(b,16)===0)return o.f3(s)
r=t+s+1
q=new Uint16Array(r)
A.o2(o.b,t,b,q)
t=o.a
p=A.ay(r,q)
return new A.a7(p===0?!1:t,q,p)},
aQ(a,b){var t,s,r,q,p,o,n,m,l,k=this
if(b<0)throw A.b(A.au("shift-amount must be posititve "+b,null))
t=k.c
if(t===0)return k
s=B.c.D(b,16)
r=B.c.L(b,16)
if(r===0)return k.f4(s)
q=t-s
if(q<=0)return k.a?$.n0():$.aQ()
p=k.b
o=new Uint16Array(q)
A.qQ(p,t,b,o)
t=k.a
n=A.ay(q,o)
m=new A.a7(n===0?!1:t,o,n)
if(t){t=p.length
if(!(s>=0&&s<t))return A.a(p,s)
if((p[s]&B.c.a_(1,r)-1)!==0)return m.aS(0,$.dh())
for(l=0;l<s;++l){if(!(l<t))return A.a(p,l)
if(p[l]!==0)return m.aS(0,$.dh())}}return m},
U(a,b){var t,s
u.kg.a(b)
t=this.a
if(t===b.a){s=A.jd(this.b,this.c,b.b,b.c)
return t?0-s:s}return t?-1:1},
be(a,b){var t,s,r,q=this,p=q.c,o=a.c
if(p<o)return a.be(q,b)
if(p===0)return $.aQ()
if(o===0)return q.a===b?q:q.aN(0)
t=p+1
s=new Uint16Array(t)
A.qM(q.b,p,a.b,o,s)
r=A.ay(t,s)
return new A.a7(r===0?!1:b,s,r)},
aZ(a,b){var t,s,r,q=this,p=q.c
if(p===0)return $.aQ()
t=a.c
if(t===0)return q.a===b?q:q.aN(0)
s=new Uint16Array(p)
A.fY(q.b,p,a.b,t,s)
r=A.ay(p,s)
return new A.a7(r===0?!1:b,s,r)},
eN(a,b){var t,s,r,q,p,o,n,m,l=this.c,k=a.c
l=l<k?l:k
t=this.b
s=a.b
r=new Uint16Array(l)
for(q=t.length,p=s.length,o=0;o<l;++o){if(!(o<q))return A.a(t,o)
n=t[o]
if(!(o<p))return A.a(s,o)
m=s[o]
if(!(o<l))return A.a(r,o)
r[o]=n&m}q=A.ay(l,r)
return new A.a7(q===0?!1:b,r,q)},
eM(a,b){var t,s,r,q,p,o=this.c,n=this.b,m=a.b,l=new Uint16Array(o),k=a.c
if(o<k)k=o
for(t=n.length,s=m.length,r=0;r<k;++r){if(!(r<t))return A.a(n,r)
q=n[r]
if(!(r<s))return A.a(m,r)
p=m[r]
if(!(r<o))return A.a(l,r)
l[r]=q&~p}for(r=k;r<o;++r){if(!(r>=0&&r<t))return A.a(n,r)
s=n[r]
if(!(r<o))return A.a(l,r)
l[r]=s}t=A.ay(o,l)
return new A.a7(t===0?!1:b,l,t)},
eO(a,b){var t,s,r,q,p,o,n,m,l=this.c,k=a.c,j=l>k?l:k,i=this.b,h=a.b,g=new Uint16Array(j)
if(l<k){t=l
s=a}else{t=k
s=this}for(r=i.length,q=h.length,p=0;p<t;++p){if(!(p<r))return A.a(i,p)
o=i[p]
if(!(p<q))return A.a(h,p)
n=h[p]
if(!(p<j))return A.a(g,p)
g[p]=o|n}m=s.b
for(r=m.length,p=t;p<j;++p){if(!(p>=0&&p<r))return A.a(m,p)
q=m[p]
if(!(p<j))return A.a(g,p)
g[p]=q}r=A.ay(j,g)
return new A.a7(r===0?!1:b,g,r)},
by(a,b){var t,s,r,q=this
if(q.c===0)return b
if(b.c===0)return q
t=q.a
if(t===b.a){if(t){t=$.dh()
return q.aZ(t,!0).eN(b.aZ(t,!0),!0).be(t,!0)}return q.eO(b,!1)}if(t){s=q
r=b}else{s=b
r=q}t=$.dh()
return s.aZ(t,!0).eM(r,!0).be(t,!0)},
I(a,b){var t,s,r=this,q=r.c
if(q===0)return b
t=b.c
if(t===0)return r
s=r.a
if(s===b.a)return r.be(b,s)
if(A.jd(r.b,q,b.b,t)>=0)return r.aZ(b,s)
return b.aZ(r,!s)},
aS(a,b){var t,s,r=this,q=r.c
if(q===0)return b.aN(0)
t=b.c
if(t===0)return r
s=r.a
if(s!==b.a)return r.be(b,s)
if(A.jd(r.b,q,b.b,t)>=0)return r.aZ(b,s)
return b.aZ(r,!s)},
ab(a,b){var t,s,r,q,p,o,n,m=this.c,l=b.c
if(m===0||l===0)return $.aQ()
t=m+l
s=this.b
r=b.b
q=new Uint16Array(t)
for(p=r.length,o=0;o<l;){if(!(o<p))return A.a(r,o)
A.o3(r[o],s,0,q,o,m);++o}p=this.a!==b.a
n=A.ay(t,q)
return new A.a7(n===0?!1:p,q,n)},
dd(a){var t,s,r,q
if(this.c<a.c)return $.aQ()
this.de(a)
t=$.mq.ah()-$.eG.ah()
s=A.ms($.mp.ah(),$.eG.ah(),$.mq.ah(),t)
r=A.ay(t,s)
q=new A.a7(!1,s,r)
return this.a!==a.a&&r>0?q.aN(0):q},
fU(a){var t,s,r,q=this
if(q.c<a.c)return q
q.de(a)
t=A.ms($.mp.ah(),0,$.eG.ah(),$.eG.ah())
s=A.ay($.eG.ah(),t)
r=new A.a7(!1,t,s)
if($.mr.ah()>0)r=r.aQ(0,$.mr.ah())
return q.a&&r.c>0?r.aN(0):r},
de(a){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d=this,c=d.c
if(c===$.o_&&a.c===$.o1&&d.b===$.nZ&&a.b===$.o0)return
t=a.b
s=a.c
r=s-1
if(!(r>=0&&r<t.length))return A.a(t,r)
q=16-B.c.gbN(t[r])
if(q>0){p=new Uint16Array(s+5)
o=A.nY(t,s,q,p)
n=new Uint16Array(c+5)
m=A.nY(d.b,c,q,n)}else{n=A.ms(d.b,0,c,c+2)
o=s
p=t
m=c}r=o-1
if(!(r>=0&&r<p.length))return A.a(p,r)
l=p[r]
k=m-o
j=new Uint16Array(m)
i=A.mt(p,o,k,j)
h=m+1
r=n.$flags|0
if(A.jd(n,m,j,i)>=0){r&2&&A.q(n)
if(!(m>=0&&m<n.length))return A.a(n,m)
n[m]=1
A.fY(n,h,j,i,n)}else{r&2&&A.q(n)
if(!(m>=0&&m<n.length))return A.a(n,m)
n[m]=0}r=o+2
g=new Uint16Array(r)
if(!(o>=0&&o<r))return A.a(g,o)
g[o]=1
A.fY(g,o+1,p,o,g)
f=m-1
for(r=n.length;k>0;){e=A.qN(l,n,f);--k
A.o3(e,g,0,n,k,o)
if(!(f>=0&&f<r))return A.a(n,f)
if(n[f]<e){i=A.mt(g,o,k,j)
A.fY(n,h,j,i,n)
while(--e,n[f]<e)A.fY(n,h,j,i,n)}--f}$.nZ=d.b
$.o_=c
$.o0=t
$.o1=s
$.mp.b=n
$.mq.b=h
$.eG.b=o
$.mr.b=q},
gX(a){var t,s,r,q,p=new A.je(),o=this.c
if(o===0)return 6707
t=this.a?83585:429689
for(s=this.b,r=s.length,q=0;q<o;++q){if(!(q<r))return A.a(s,q)
t=p.$2(t,s[q])}return new A.jf().$1(t)},
ag(a,b){if(b==null)return!1
return b instanceof A.a7&&this.U(0,b)===0},
V(a,b){if(b.c===0)throw A.b(B.aX)
return this.dd(b)},
cP(a){var t,s,r,q
for(t=this.c-1,s=this.b,r=s.length,q=0;t>=0;--t){if(!(t<r))return A.a(s,t)
q=q*65536+s[t]}return this.a?-q:q},
u(a){var t,s,r,q,p,o=this,n=o.c
if(n===0)return"0"
if(n===1){if(o.a){n=o.b
if(0>=n.length)return A.a(n,0)
return B.c.u(-n[0])}n=o.b
if(0>=n.length)return A.a(n,0)
return B.c.u(n[0])}t=A.h([],u.s)
n=o.a
s=n?o.aN(0):o
while(s.c>1){r=$.n_()
if(r.c===0)A.d(B.aX)
q=s.fU(r).u(0)
B.a.i(t,q)
p=q.length
if(p===1)B.a.i(t,"000")
if(p===2)B.a.i(t,"00")
if(p===3)B.a.i(t,"0")
s=s.dd(r)}r=s.b
if(0>=r.length)return A.a(r,0)
B.a.i(t,B.c.u(r[0]))
if(n)B.a.i(t,"-")
return new A.cQ(t,u.hF).ba(0)},
$ial:1}
A.je.prototype={
$2(a,b){a=a+b&536870911
a=a+((a&524287)<<10)&536870911
return a^a>>>6},
$S:2}
A.jf.prototype={
$1(a){a=a+((a&67108863)<<3)&536870911
a^=a>>>11
return a+((a&16383)<<15)&536870911},
$S:1}
A.hV.prototype={
$0(){var t=this
return A.d(A.au("("+t.a+", "+t.b+", "+t.c+", "+t.d+", "+t.e+", "+t.f+", "+t.r+", "+t.w+")",null))},
$S:74}
A.c0.prototype={
ag(a,b){var t
if(b==null)return!1
t=!1
if(b instanceof A.c0)if(this.a===b.a)t=this.b===b.b
return t},
gX(a){return A.cf(this.a,this.b,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d)},
U(a,b){var t
u.cs.a(b)
t=B.c.U(this.a,b.a)
if(t!==0)return t
return B.c.U(this.b,b.b)},
u(a){var t=this,s=A.qb(A.qy(t)),r=A.fe(A.nM(t)),q=A.fe(A.nL(t)),p=A.fe(A.qu(t)),o=A.fe(A.qw(t)),n=A.fe(A.qx(t)),m=A.no(A.qv(t)),l=t.b,k=l===0?"":A.no(l)
return s+"-"+r+"-"+q+" "+p+":"+o+":"+n+"."+m+k+"Z"},
$ial:1}
A.h3.prototype={
u(a){return this.O()},
$iP:1}
A.Y.prototype={}
A.f7.prototype={
u(a){var t=this.a
if(t!=null)return"Assertion failed: "+A.fg(t)
return"Assertion failed"}}
A.eA.prototype={}
A.bh.prototype={
gc7(){return"Invalid argument"+(!this.a?"(s)":"")},
gc6(){return""},
u(a){var t=this,s=t.c,r=s==null?"":" ("+s+")",q=t.d,p=q==null?"":": "+A.E(q),o=t.gc7()+r+p
if(!t.a)return o
return o+t.gc6()+": "+A.fg(t.gcH())},
gcH(){return this.b}}
A.bM.prototype={
gcH(){return A.oG(this.b)},
gc7(){return"RangeError"},
gc6(){var t,s=this.e,r=this.f
if(s==null)t=r!=null?": Not less than or equal to "+A.E(r):""
else if(r==null)t=": Not greater than or equal to "+A.E(s)
else if(r>s)t=": Not in inclusive range "+A.E(s)+".."+A.E(r)
else t=r<s?": Valid value range is empty":": Only valid value is "+A.E(s)
return t}}
A.fj.prototype={
gcH(){return A.A(this.b)},
gc7(){return"RangeError"},
gc6(){if(A.A(this.b)<0)return": index must not be negative"
var t=this.f
if(t===0)return": no indices are valid"
return": index should be less than "+t},
$ibM:1,
gl(a){return this.f}}
A.eD.prototype={
u(a){return"Unsupported operation: "+this.a}}
A.fU.prototype={
u(a){return"UnimplementedError: "+this.a}}
A.cR.prototype={
u(a){return"Bad state: "+this.a}}
A.fc.prototype={
u(a){var t=this.a
if(t==null)return"Concurrent modification during iteration."
return"Concurrent modification during iteration: "+A.fg(t)+"."}}
A.fK.prototype={
u(a){return"Out of Memory"},
$iY:1}
A.ez.prototype={
u(a){return"Stack Overflow"},
$iY:1}
A.jm.prototype={
u(a){return"Exception: "+this.a}}
A.c.prototype={
u(a){var t,s,r,q,p,o,n,m,l,k,j,i=this.a,h=""!==i?"FormatException: "+i:"FormatException",g=this.c,f=this.b
if(typeof f=="string"){if(g!=null)t=g<0||g>f.length
else t=!1
if(t)g=null
if(g==null){if(f.length>78)f=B.e.ak(f,0,75)+"..."
return h+"\n"+f}for(s=f.length,r=1,q=0,p=!1,o=0;o<g;++o){if(!(o<s))return A.a(f,o)
n=f.charCodeAt(o)
if(n===10){if(q!==o||!p)++r
q=o+1
p=!1}else if(n===13){++r
q=o+1
p=!0}}h=r>1?h+(" (at line "+r+", character "+(g-q+1)+")\n"):h+(" (at character "+(g+1)+")\n")
for(o=g;o<s;++o){if(!(o>=0))return A.a(f,o)
n=f.charCodeAt(o)
if(n===10||n===13){s=o
break}}m=""
if(s-q>78){l="..."
if(g-q<75){k=q+75
j=q}else{if(s-g<75){j=s-75
k=s
l=""}else{j=g-36
k=g+36}m="..."}}else{k=s
j=q
l=""}return h+m+B.e.ak(f,j,k)+l+"\n"+B.e.ab(" ",g-j+m.length)+"^\n"}else return g!=null?h+(" (at offset "+A.E(g)+")"):h}}
A.fm.prototype={
u(a){return"IntegerDivisionByZeroException"},
$iY:1}
A.l.prototype={
bu(a,b,c){var t=A.ak(this)
return A.nH(this,t.ad(c).k("1(l.E)").a(b),t.k("l.E"),c)},
q(a,b){var t
for(t=this.gE(this);t.t();)if(J.k(t.gA(),b))return!0
return!1},
aE(a,b){var t,s,r=this.gE(this)
if(!r.t())return""
t=J.cp(r.gA())
if(!r.t())return t
if(b.length===0){s=t
do s+=J.cp(r.gA())
while(r.t())}else{s=t
do s=s+b+J.cp(r.gA())
while(r.t())}return s.charCodeAt(0)==0?s:s},
ba(a){return this.aE(0,"")},
J(a,b){var t
A.ak(this).k("o(l.E)").a(b)
for(t=this.gE(this);t.t();)if(b.$1(t.gA()))return!0
return!1},
aM(a){return A.bI(this,A.ak(this).k("l.E"))},
gl(a){var t,s=this.gE(this)
for(t=0;s.t();)++t
return t},
gaq(a){return!this.gE(this).t()},
a1(a,b){var t,s
A.bN(b,"index")
t=this.gE(this)
for(s=b;t.t();){if(s===0)return t.gA();--s}throw A.b(A.hZ(b,b-s,this,null,"index"))},
u(a){return A.qh(this,"(",")")}}
A.eI.prototype={
a1(a,b){var t=this.a
if(0>b||b>=t)A.d(A.hZ(b,t,this,null,"index"))
return this.b.$1(b)},
gl(a){return this.a}}
A.ar.prototype={
u(a){return"MapEntry("+A.E(this.a)+": "+A.E(this.b)+")"}}
A.es.prototype={
gX(a){return A.G.prototype.gX.call(this,0)},
u(a){return"null"}}
A.G.prototype={$iG:1,
ag(a,b){return this===b},
gX(a){return A.cg(this)},
u(a){return"Instance of '"+A.fM(this)+"'"},
gar(a){return A.uu(this)},
toString(){return this.u(this)}}
A.dG.prototype={
gE(a){return new A.fO(this.a)}}
A.fO.prototype={
gA(){return this.d},
t(){var t,s,r,q=this,p=q.b=q.c,o=q.a,n=o.length
if(p===n){q.d=-1
return!1}if(!(p<n))return A.a(o,p)
t=o.charCodeAt(p)
s=p+1
if((t&64512)===55296&&s<n){if(!(s<n))return A.a(o,s)
r=o.charCodeAt(s)
if((r&64512)===56320){q.c=s+1
q.d=65536+((t&1023)<<10)+(r&1023)
return!0}}q.c=s
q.d=t
return!0},
$iR:1}
A.a_.prototype={
gl(a){return this.a.length},
u(a){var t=this.a
return t.charCodeAt(0)==0?t:t},
$iqH:1}
A.hY.prototype={
eD(a0,a1){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b=this,a=a0.length
for(t=0;t<a;++t){s=a0[t]
if(s>b.b)b.b=s
if(s<b.c)b.c=s}s=b.b
if(s>15)throw A.b(B.em)
r=s+1
q=new Uint16Array(r)
for(p=0;p<a;++p){o=a0[p]
if(o!==0){if(!(o>=0&&o<r))return A.a(q,o)
n=q[o]
if(!(o<r))return A.a(q,o)
q[o]=n+1}}for(m=1,l=1;l<=s;++l){m=(m<<1>>>0)-q[l]
if(m<0)throw A.b(B.jr)}if(m>0)r=s>(a1?0:1)
else r=!1
if(r)throw A.b(B.i1)
k=B.c.a_(1,s)
s=b.a=new Uint32Array(k)
for(r=b.b,n=a0.length,j=1,i=0,h=2;j<=r;){for(g=j<<16,t=0;t<a;++t){if(!(t<n))return A.a(a0,t)
if(a0[t]===j){for(f=i,e=0,d=0;d<j;++d){e=(e<<1|f&1)>>>0
f=f>>>1}for(c=(g|t)>>>0,d=e;d<k;d+=h){if(!(d>=0&&d<k))return A.a(s,d)
s[d]=c}++i}}++j
i=i<<1>>>0
h=h<<1>>>0}}}
A.jb.prototype={}
A.lk.prototype={
ht(a,b,c,d,e){var t=b.a
b.a=B.ai
try{this.hi(a,b,c,e)}finally{b.shm(t)}},
hi(a,b,c,d){var t,s,r,q,p,o,n,m,l,k
if(d===8)t=9
else t=d==null?15:d
s=(t-8<<4|8)>>>0
b.au(s)
r=s*256
for(q=0;p=(q|0)>>>0,B.c.L(r+p,31)!==0;)++q
b.au(p)
o=a.c
n=A.ur(a)
a.c=o
p=c==null?6:c
m=d==null?15:d
l=a.gl(0)
A.qc(a,l,p,b,m)
p=n&255
m=n>>>24&255
l=n>>>16&255
k=n>>>8&255
if(b.a===B.ai){b.au(m)
b.au(l)
b.au(k)
b.au(p)}else{b.au(p)
b.au(k)
b.au(l)
b.au(m)}}}
A.cV.prototype={
O(){return"_DeflateFlushMode."+this.b}}
A.hX.prototype={
fn(a,b,c){var t,s,r,q,p,o,n=this
if(c===8)c=9
t=!0
if(c>=9)if(c<=15)t=a>9
if(t)throw A.b(A.au("Invalid Deflate parameters",null))
s=n.fi(a)
if(s==null)return!1
$.bi.b=s
n.p1=new Uint16Array(1146)
n.p2=new Uint16Array(122)
n.p3=new Uint16Array(78)
if(b!=null&&b>=0){t=b+262
r=9
for(;;){if(!(r<c&&B.c.a8(1,r)<=t))break;++r}t=b+2
q=10
for(;;){if(!(q<14&&B.c.a8(1,q)<t))break;++q}p=q
c=r}else p=14
n.as=c
t=n.Q=B.c.a8(1,c)
n.at=t-1
n.db=15
n.cy=32768
n.dx=32767
n.dy=5
n.ax=new Uint8Array(t*2)
n.ch=new Uint16Array(t)
n.CW=new Uint16Array(32768)
t=n.y1=B.c.a8(1,p)
o=t*4
n.f=new Uint8Array(o)
n.r=o
n.aP=t
n.xr=3*t
n.k4=a
n.w=n.x=n.ok=0
n.c=113
n.d=0
t=n.p4
t.a=n.p1
t.c=$.pD()
t=n.R8
t.a=n.p2
t.c=$.pC()
t=n.RG
t.a=n.p3
t.c=$.pB()
n.ap=n.ao=0
n.aJ=8
n.dq()
n.ay=2*n.Q
n.k2=n.fr=n.id=0
n.fx=n.k3=2
n.cx=n.go=0
return!0},
f_(a){var t,s,r,q,p=this,o=p.x
o===$&&A.f()
if(o!==0)p.ca()
o=p.a
t=o.c
o=o.d
o===$&&A.f()
s=!0
if(t>=o){o=p.k2
o===$&&A.f()
if(o===0)o=a!==B.ag&&p.c!==666
else o=s}else o=s
if(o){switch($.bi.ah().e){case 0:r=p.f2(a)
break
case 1:r=p.f0(a)
break
case 2:r=p.f1(a)
break
default:r=-1
break}o=r===2
if(o||r===3)p.c=666
if(r===0||o)return 0
if(r===1){if(a===B.pP){p.a5(2,3)
o=$.m8()
p.b8(256,o)
p.e6()
t=p.aJ
t===$&&A.f()
s=p.ap
s===$&&A.f()
if(1+t+10-s<9){p.a5(2,3)
p.b8(256,o)
p.e6()}p.aJ=7}else{p.e_(0,0,!1)
if(a===B.pQ){o=p.cy
o===$&&A.f()
t=p.CW
q=0
for(;q<o;++q){t===$&&A.f()
t.$flags&2&&A.q(t)
if(!(q<t.length))return A.a(t,q)
t[q]=0}}}p.ca()}}if(a!==B.R)return 0
return 1},
dq(){var t=this,s=t.p1
s===$&&A.f()
B.ac.cD(s,0,572,0)
s=t.p2
s===$&&A.f()
B.ac.cD(s,0,60,0)
s=t.p3
s===$&&A.f()
B.ac.cD(s,0,38,0)
s=t.p1
s.$flags&2&&A.q(s)
s[512]=1
t.y2=t.aW=t.al=t.R=0},
cl(a,b){var t,s,r,q,p,o,n=this.ry
if(!(b>=0&&b<573))return A.a(n,b)
t=n[b]
s=b<<1>>>0
r=n.$flags|0
q=this.x2
for(;;){p=this.to
p===$&&A.f()
if(!(s<=p))break
if(s<p){p=s+1
if(!(p>=0&&p<573))return A.a(n,p)
p=n[p]
if(!(s>=0&&s<573))return A.a(n,s)
p=A.np(a,p,n[s],q)}else p=!1
if(p)++s
if(!(s>=0&&s<573))return A.a(n,s)
if(A.np(a,t,n[s],q))break
p=n[s]
r&2&&A.q(n)
if(!(b>=0&&b<573))return A.a(n,b)
n[b]=p
o=s<<1>>>0
b=s
s=o}r&2&&A.q(n)
if(!(b>=0&&b<573))return A.a(n,b)
n[b]=t},
dS(a,b){var t,s,r,q,p,o,n,m,l,k,j,i=a.length
if(1>=i)return A.a(a,1)
t=a[1]
if(t===0){s=138
r=3}else{s=7
r=4}q=(b+1)*2+1
a.$flags&2&&A.q(a)
if(!(q>=0&&q<i))return A.a(a,q)
a[q]=65535
for(q=this.p3,p=0,o=-1,n=0;p<=b;t=l){++p
m=p*2+1
if(!(m<i))return A.a(a,m)
l=a[m];++n
if(n<s&&t===l)continue
else{k=3
if(n<r){q===$&&A.f()
m=t*2
if(!(m<78))return A.a(q,m)
j=q[m]
q.$flags&2&&A.q(q)
q[m]=j+n}else if(t!==0){if(t!==o){q===$&&A.f()
m=t*2
if(!(m<78))return A.a(q,m)
j=q[m]
q.$flags&2&&A.q(q)
q[m]=j+1}q===$&&A.f()
m=q[32]
q.$flags&2&&A.q(q)
q[32]=m+1}else if(n<=10){q===$&&A.f()
m=q[34]
q.$flags&2&&A.q(q)
q[34]=m+1}else{q===$&&A.f()
m=q[36]
q.$flags&2&&A.q(q)
q[36]=m+1}}if(l===0){r=k
s=138}else if(t===l){r=k
s=6}else{s=7
r=4}o=t
n=0}},
eU(){var t,s,r=this,q=r.p1
q===$&&A.f()
t=r.p4.b
t===$&&A.f()
r.dS(q,t)
t=r.p2
t===$&&A.f()
q=r.R8.b
q===$&&A.f()
r.dS(t,q)
r.RG.c_(r)
for(s=18;s>=3;--s){q=r.p3
q===$&&A.f()
t=$.n2()
if(!(s<t.length))return A.a(t,s)
t=t[s]*2+1
if(!(t<78))return A.a(q,t)
if(q[t]!==0)break}q=r.al
q===$&&A.f()
r.al=q+(3*(s+1)+5+5+4)
return s},
h2(a,b,c){var t,s,r,q,p=this
p.a5(a-257,5)
t=b-1
p.a5(t,5)
p.a5(c-4,4)
for(s=0;s<c;++s){r=p.p3
r===$&&A.f()
q=$.n2()
if(!(s<q.length))return A.a(q,s)
q=q[s]*2+1
if(!(q<78))return A.a(r,q)
p.a5(r[q],3)}r=p.p1
r===$&&A.f()
p.dU(r,a-1)
r=p.p2
r===$&&A.f()
p.dU(r,t)},
dU(a,b){var t,s,r,q,p,o,n,m,l,k,j,i,h=this,g=a.length
if(1>=g)return A.a(a,1)
t=a[1]
if(t===0){s=138
r=3}else{s=7
r=4}for(q=0,p=-1,o=0;q<=b;t=m){++q
n=q*2+1
if(!(n<g))return A.a(a,n)
m=a[n];++o
if(o<s&&t===m)continue
else{l=3
if(o<r){n=t*2
k=n+1
do{j=h.p3
j===$&&A.f()
if(!(n<78))return A.a(j,n)
i=j[n]
if(!(k<78))return A.a(j,k)
h.a5(i&65535,j[k]&65535)}while(--o,o!==0)}else if(t!==0){if(t!==p){n=h.p3
n===$&&A.f()
k=t*2
if(!(k<78))return A.a(n,k)
j=n[k];++k
if(!(k<78))return A.a(n,k)
h.a5(j&65535,n[k]&65535);--o}n=h.p3
n===$&&A.f()
h.a5(n[32]&65535,n[33]&65535)
h.a5(o-3,2)}else{n=h.p3
if(o<=10){n===$&&A.f()
h.a5(n[34]&65535,n[35]&65535)
h.a5(o-3,3)}else{n===$&&A.f()
h.a5(n[36]&65535,n[37]&65535)
h.a5(o-11,7)}}}if(m===0){r=l
s=138}else if(t===m){r=l
s=6}else{s=7
r=4}p=t
o=0}},
fH(a,b,c){var t,s,r=this
if(c===0)return
t=r.f
t===$&&A.f()
s=r.x
s===$&&A.f()
B.f.aC(t,s,s+c,a,b)
r.x=r.x+c},
aw(a){var t,s=this.f
s===$&&A.f()
t=this.x
t===$&&A.f()
this.x=t+1
s.$flags&2&&A.q(s)
if(!(t>=0&&t<s.length))return A.a(s,t)
s[t]=a},
b8(a,b){var t,s=a*2,r=b.length
if(!(s<r))return A.a(b,s)
t=b[s];++s
if(!(s<r))return A.a(b,s)
this.a5(t&65535,b[s]&65535)},
a5(a,b){var t,s=this,r=s.ap
r===$&&A.f()
t=s.ao
if(r>16-b){t===$&&A.f()
r=s.ao=(t|B.c.a_(a,r)&65535)>>>0
s.aw(r)
s.aw(A.aP(r,8))
s.ao=A.aP(a,16-s.ap)
s.ap=s.ap+(b-16)}else{t===$&&A.f()
s.ao=(t|B.c.a_(a,r)&65535)>>>0
s.ap=r+b}},
bo(a,b){var t,s,r,q,p,o=this,n=o.f
n===$&&A.f()
t=o.aP
t===$&&A.f()
s=o.y2
s===$&&A.f()
s=t+s*2
t=A.aP(a,8)
n.$flags&2&&A.q(n)
if(!(s<n.length))return A.a(n,s)
n[s]=t
t=o.f
s=o.aP
n=o.y2
s=s+n*2+1
t.$flags&2&&A.q(t)
r=t.length
if(!(s<r))return A.a(t,s)
t[s]=a
s=o.xr
s===$&&A.f()
s+=n
if(!(s<r))return A.a(t,s)
t[s]=b
o.y2=n+1
if(a===0){n=o.p1
n===$&&A.f()
t=b*2
if(!(t>=0&&t<1146))return A.a(n,t)
s=n[t]
n.$flags&2&&A.q(n)
n[t]=s+1}else{n=o.aW
n===$&&A.f()
o.aW=n+1
n=o.p1
n===$&&A.f()
t=$.n4()
if(!(b>=0&&b<t.length))return A.a(t,b)
t=(t[b]+256+1)*2
if(!(t<1146))return A.a(n,t)
s=n[t]
n.$flags&2&&A.q(n)
n[t]=s+1
s=o.p2
s===$&&A.f()
t=A.o7(a-1)*2
if(!(t<122))return A.a(s,t)
n=s[t]
s.$flags&2&&A.q(s)
s[t]=n+1}n=o.y2
if((n&8191)===0){t=o.k4
t===$&&A.f()
t=t>2}else t=!1
if(t){q=n*8
n=o.id
n===$&&A.f()
t=o.fr
t===$&&A.f()
for(p=0;p<30;++p){s=o.p2
s===$&&A.f()
r=p*2
if(!(r<122))return A.a(s,r)
r=s[r]
s=$.m7()
if(!(p<s.length))return A.a(s,p)
q+=r*(5+s[p])}q=A.aP(q,3)
s=o.aW
s===$&&A.f()
r=o.y2
if(s<r/2&&q<(n-t)/2)return!0
n=r}t=o.y1
t===$&&A.f()
return n===t-1},
d8(a,b){var t,s,r,q,p,o,n,m,l=this,k=l.y2
k===$&&A.f()
if(k!==0){t=0
do{k=l.f
k===$&&A.f()
s=l.aP
s===$&&A.f()
s+=t*2
r=k.length
if(!(s<r))return A.a(k,s)
q=k[s];++s
if(!(s<r))return A.a(k,s)
p=q<<8&65280|k[s]&255
s=l.xr
s===$&&A.f()
s+=t
if(!(s<r))return A.a(k,s)
o=k[s]&255;++t
if(p===0)l.b8(o,a)
else{k=$.n4()
if(!(o<k.length))return A.a(k,o)
n=k[o]
l.b8(n+256+1,a)
k=$.n3()
if(!(n<k.length))return A.a(k,n)
m=k[n]
if(m!==0){k=$.pz()
if(!(n<k.length))return A.a(k,n)
l.a5(o-k[n],m)}--p
n=A.o7(p)
l.b8(n,b)
k=$.m7()
if(!(n<k.length))return A.a(k,n)
m=k[n]
if(m!==0){k=$.py()
if(!(n<k.length))return A.a(k,n)
l.a5(p-k[n],m)}}}while(t<l.y2)}l.b8(256,a)
if(513>=a.length)return A.a(a,513)
l.aJ=a[513]},
es(){var t,s,r,q,p
for(t=this.p1,s=0,r=0;s<7;){t===$&&A.f()
q=s*2
if(!(q<1146))return A.a(t,q)
r+=t[q];++s}for(p=0;s<128;){t===$&&A.f()
q=s*2
if(!(q<1146))return A.a(t,q)
p+=t[q];++s}while(s<256){t===$&&A.f()
q=s*2
if(!(q<1146))return A.a(t,q)
r+=t[q];++s}this.y=r>A.aP(p,2)?0:1},
e6(){var t=this,s=t.ap
s===$&&A.f()
if(s===16){s=t.ao
s===$&&A.f()
t.aw(s)
t.aw(A.aP(s,8))
t.ap=t.ao=0}else if(s>=8){s=t.ao
s===$&&A.f()
t.aw(s)
t.ao=A.aP(t.ao,8)
t.ap=t.ap-8}},
d_(){var t=this,s=t.ap
s===$&&A.f()
if(s>8){s=t.ao
s===$&&A.f()
t.aw(s)
t.aw(A.aP(s,8))}else if(s>0){s=t.ao
s===$&&A.f()
t.aw(s)}t.ap=t.ao=0},
aV(a){var t,s,r,q,p,o=this,n=o.fr
n===$&&A.f()
if(n>=0)t=n
else t=-1
s=o.id
s===$&&A.f()
n=s-n
s=o.k4
s===$&&A.f()
if(s>0){if(o.y===2)o.es()
o.p4.c_(o)
o.R8.c_(o)
r=o.eU()
s=o.al
s===$&&A.f()
q=A.aP(s+3+7,3)
s=o.R
s===$&&A.f()
p=A.aP(s+3+7,3)
if(p<=q)q=p}else{p=n+5
q=p
r=0}if(n+4<=q&&t!==-1)o.e_(t,n,a)
else if(p===q){o.a5(2+(a?1:0),3)
o.d8($.m8(),$.n5())}else{o.a5(4+(a?1:0),3)
n=o.p4.b
n===$&&A.f()
t=o.R8.b
t===$&&A.f()
o.h2(n+1,t+1,r+1)
t=o.p1
t===$&&A.f()
n=o.p2
n===$&&A.f()
o.d8(t,n)}o.dq()
if(a)o.d_()
o.fr=o.id
o.ca()},
f2(a){var t,s,r,q,p,o=this,n=o.r
n===$&&A.f()
t=n-5
t=65535>t?t:65535
for(n=a===B.ag;;){s=o.k2
s===$&&A.f()
if(s<=1){o.c8()
s=o.k2
r=s===0
if(r&&n)return 0
if(r)break}r=o.id
r===$&&A.f()
s=o.id=r+s
o.k2=0
r=o.fr
r===$&&A.f()
q=r+t
if(s>=q){o.k2=s-q
o.id=q
o.aV(!1)}s=o.id
r=o.fr
p=o.Q
p===$&&A.f()
if(s-r>=p-262)o.aV(!1)}n=a===B.R
o.aV(n)
return n?3:1},
e_(a,b,c){var t,s=this
s.a5(c?1:0,3)
s.d_()
s.aJ=8
s.aw(b)
s.aw(A.aP(b,8))
t=(~b>>>0)+65536&65535
s.aw(t)
s.aw(A.aP(t,8))
t=s.ax
t===$&&A.f()
s.fH(t,a,b)},
c8(){var t,s,r,q,p,o,n,m,l,k,j,i=this,h=i.a
do{t=i.ay
t===$&&A.f()
s=i.k2
s===$&&A.f()
r=i.id
r===$&&A.f()
q=t-s-r
if(q===0&&r===0&&s===0){t=i.Q
t===$&&A.f()
q=t}else{t=i.Q
t===$&&A.f()
if(r>=t+t-262){s=i.ax
s===$&&A.f()
B.f.aC(s,0,t,s,t)
t=i.k1
p=i.Q
i.k1=t-p
i.id=i.id-p
t=i.fr
t===$&&A.f()
i.fr=t-p
t=i.cy
t===$&&A.f()
s=i.CW
s===$&&A.f()
r=s.length
o=s.$flags|0
n=t
m=n
do{--n
if(!(n>=0&&n<r))return A.a(s,n)
l=s[n]&65535
t=l>=p?l-p:0
o&2&&A.q(s)
s[n]=t}while(--m,m!==0)
t=i.ch
t===$&&A.f()
s=t.length
r=t.$flags|0
n=p
m=n
do{--n
if(!(n>=0&&n<s))return A.a(t,n)
l=t[n]&65535
o=l>=p?l-p:0
r&2&&A.q(t)
t[n]=o}while(--m,m!==0)
q+=p}}t=h.c
s=h.d
s===$&&A.f()
if(t>=s)return
t=i.ax
t===$&&A.f()
m=i.fI(t,i.id+i.k2,q)
t=i.k2=i.k2+m
if(t>=3){s=i.ax
r=i.id
o=s.length
if(r>>>0!==r||r>=o)return A.a(s,r)
k=s[r]&255
i.cx=k
j=i.dy
j===$&&A.f()
j=B.c.a_(k,j);++r
if(!(r<o))return A.a(s,r)
r=s[r]
s=i.dx
s===$&&A.f()
i.cx=((j^r&255)&s)>>>0}}while(t<262&&!(h.c>=h.d))},
f0(a){var t,s,r,q,p,o,n,m,l,k,j,i=this
for(t=a===B.ag,s=$.bi.a,r=0;;){q=i.k2
q===$&&A.f()
if(q<262){i.c8()
q=i.k2
if(q<262&&t)return 0
if(q===0)break}if(q>=3){q=i.cx
q===$&&A.f()
p=i.dy
p===$&&A.f()
p=B.c.a_(q,p)
q=i.ax
q===$&&A.f()
o=i.id
o===$&&A.f()
n=o+2
if(!(n>=0&&n<q.length))return A.a(q,n)
n=q[n]
q=i.dx
q===$&&A.f()
q=((p^n&255)&q)>>>0
i.cx=q
n=i.CW
n===$&&A.f()
if(!(q<n.length))return A.a(n,q)
p=n[q]
r=p&65535
m=i.ch
m===$&&A.f()
l=i.at
l===$&&A.f()
l=(o&l)>>>0
m.$flags&2&&A.q(m)
if(!(l>=0&&l<m.length))return A.a(m,l)
m[l]=p
n.$flags&2&&A.q(n)
n[q]=o}if(r!==0){q=i.id
q===$&&A.f()
p=i.Q
p===$&&A.f()
p=(q-r&65535)<=p-262
q=p}else q=!1
if(q){q=i.ok
q===$&&A.f()
if(q!==2)i.fx=i.du(r)}q=i.fx
q===$&&A.f()
p=i.id
if(q>=3){p===$&&A.f()
k=i.bo(p-i.k1,q-3)
q=i.k2
p=i.fx
q-=p
i.k2=q
o=$.bi.b
if(o===$.bi)A.d(A.i6(s))
if(p<=o.b&&q>=3){q=i.fx=p-1
do{p=i.id=i.id+1
o=i.cx
o===$&&A.f()
n=i.dy
n===$&&A.f()
n=B.c.a_(o,n)
o=i.ax
o===$&&A.f()
m=p+2
if(!(m>=0&&m<o.length))return A.a(o,m)
m=o[m]
o=i.dx
o===$&&A.f()
o=((n^m&255)&o)>>>0
i.cx=o
m=i.CW
m===$&&A.f()
if(!(o<m.length))return A.a(m,o)
n=m[o]
r=n&65535
l=i.ch
l===$&&A.f()
j=i.at
j===$&&A.f()
j=(p&j)>>>0
l.$flags&2&&A.q(l)
if(!(j>=0&&j<l.length))return A.a(l,j)
l[j]=n
m.$flags&2&&A.q(m)
m[o]=p}while(q=i.fx=q-1,q!==0)
i.id=p+1}else{q=i.id=i.id+p
i.fx=0
p=i.ax
p===$&&A.f()
o=p.length
if(!(q>=0&&q<o))return A.a(p,q)
n=p[q]&255
i.cx=n
m=i.dy
m===$&&A.f()
m=B.c.a_(n,m);++q
if(!(q<o))return A.a(p,q)
q=p[q]
p=i.dx
p===$&&A.f()
i.cx=((m^q&255)&p)>>>0}}else{q=i.ax
q===$&&A.f()
p===$&&A.f()
if(!(p>=0&&p<q.length))return A.a(q,p)
k=i.bo(0,q[p]&255)
i.k2=i.k2-1
i.id=i.id+1}if(k)i.aV(!1)}t=a===B.R
i.aV(t)
return t?3:1},
f1(a){var t,s,r,q,p,o,n,m,l,k,j,i,h=this
for(t=a===B.ag,s=$.bi.a,r=0;;){q=h.k2
q===$&&A.f()
if(q<262){h.c8()
q=h.k2
if(q<262&&t)return 0
if(q===0)break}if(q>=3){q=h.cx
q===$&&A.f()
p=h.dy
p===$&&A.f()
p=B.c.a_(q,p)
q=h.ax
q===$&&A.f()
o=h.id
o===$&&A.f()
n=o+2
if(!(n>=0&&n<q.length))return A.a(q,n)
n=q[n]
q=h.dx
q===$&&A.f()
q=((p^n&255)&q)>>>0
h.cx=q
n=h.CW
n===$&&A.f()
if(!(q<n.length))return A.a(n,q)
p=n[q]
r=p&65535
m=h.ch
m===$&&A.f()
l=h.at
l===$&&A.f()
l=(o&l)>>>0
m.$flags&2&&A.q(m)
if(!(l>=0&&l<m.length))return A.a(m,l)
m[l]=p
n.$flags&2&&A.q(n)
n[q]=o}q=h.fx
q===$&&A.f()
h.k3=q
h.fy=h.k1
h.fx=2
p=!1
if(r!==0){o=$.bi.b
if(o===$.bi)A.d(A.i6(s))
if(q<o.b){q=h.id
q===$&&A.f()
p=h.Q
p===$&&A.f()
p=(q-r&65535)<=p-262
q=p}else q=p}else q=p
p=2
if(q){q=h.ok
q===$&&A.f()
if(q!==2){q=h.du(r)
h.fx=q}else q=p
o=!1
if(q<=5)if(h.ok!==1){if(q===3){o=h.id
o===$&&A.f()
o=o-h.k1>4096}}else o=!0
if(o){h.fx=2
q=p}}else q=p
p=h.k3
if(p>=3&&q<=p){q=h.id
q===$&&A.f()
k=q+h.k2-3
j=h.bo(q-1-h.fy,p-3)
p=h.k2
q=h.k3
h.k2=p-(q-1)
q=h.k3=q-2
do{p=h.id=h.id+1
if(p<=k){o=h.cx
o===$&&A.f()
n=h.dy
n===$&&A.f()
n=B.c.a_(o,n)
o=h.ax
o===$&&A.f()
m=p+2
if(!(m>=0&&m<o.length))return A.a(o,m)
m=o[m]
o=h.dx
o===$&&A.f()
o=((n^m&255)&o)>>>0
h.cx=o
m=h.CW
m===$&&A.f()
if(!(o<m.length))return A.a(m,o)
n=m[o]
r=n&65535
l=h.ch
l===$&&A.f()
i=h.at
i===$&&A.f()
i=(p&i)>>>0
l.$flags&2&&A.q(l)
if(!(i>=0&&i<l.length))return A.a(l,i)
l[i]=n
m.$flags&2&&A.q(m)
m[o]=p}}while(q=h.k3=q-1,q!==0)
h.go=0
h.fx=2
h.id=p+1
if(j)h.aV(!1)}else{q=h.go
q===$&&A.f()
if(q!==0){q=h.ax
q===$&&A.f()
p=h.id
p===$&&A.f();--p
if(!(p>=0&&p<q.length))return A.a(q,p)
if(h.bo(0,q[p]&255))h.aV(!1)
h.id=h.id+1
h.k2=h.k2-1}else{h.go=1
q=h.id
q===$&&A.f()
h.id=q+1
h.k2=h.k2-1}}}t=h.go
t===$&&A.f()
if(t!==0){t=h.ax
t===$&&A.f()
s=h.id
s===$&&A.f();--s
if(!(s>=0&&s<t.length))return A.a(t,s)
h.bo(0,t[s]&255)
h.go=0}t=a===B.R
h.aV(t)
return t?3:1},
du(a0){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c=this,b=$.bi.ah().d,a=c.id
a===$&&A.f()
t=c.k3
t===$&&A.f()
s=c.Q
s===$&&A.f()
s-=262
r=a>s?a-s:0
q=$.bi.ah().c
s=c.at
s===$&&A.f()
p=c.ax
p===$&&A.f()
o=c.ch
o===$&&A.f()
n=c.id+258
m=a+t
l=m-1
k=p.length
if(!(l>=0&&l<k))return A.a(p,l)
j=p[l]
if(!(m>=0&&m<k))return A.a(p,m)
i=p[m]
if(c.k3>=$.bi.ah().a)b=b>>>2
m=c.k2
m===$&&A.f()
if(q>m)q=m
m=o.length
h=n-258
g=t
f=a
do{A:{a=a0+g
if(!(a>=0&&a<k))return A.a(p,a)
t=!0
if(p[a]===i){--a
if(!(a>=0))return A.a(p,a)
if(p[a]===j){if(!(a0>=0&&a0<k))return A.a(p,a0)
a=p[a0]
if(!(f>=0&&f<k))return A.a(p,f)
if(a===p[f]){e=a0+1
if(!(e<k))return A.a(p,e)
a=p[e]
t=f+1
if(!(t<k))return A.a(p,t)
t=a!==p[t]
a=t}else{a=t
e=a0}}else{a=t
e=a0}}else{a=t
e=a0}if(a)break A
f+=2;++e
do{++f
if(!(f>=0&&f<k))return A.a(p,f)
a=p[f];++e
if(!(e>=0&&e<k))return A.a(p,e)
t=!1
if(a===p[e]){++f
if(!(f<k))return A.a(p,f)
a=p[f];++e
if(!(e<k))return A.a(p,e)
if(a===p[e]){++f
if(!(f<k))return A.a(p,f)
a=p[f];++e
if(!(e<k))return A.a(p,e)
if(a===p[e]){++f
if(!(f<k))return A.a(p,f)
a=p[f];++e
if(!(e<k))return A.a(p,e)
if(a===p[e]){++f
if(!(f<k))return A.a(p,f)
a=p[f];++e
if(!(e<k))return A.a(p,e)
if(a===p[e]){++f
if(!(f<k))return A.a(p,f)
a=p[f];++e
if(!(e<k))return A.a(p,e)
if(a===p[e]){++f
if(!(f<k))return A.a(p,f)
a=p[f];++e
if(!(e<k))return A.a(p,e)
if(a===p[e]){++f
if(!(f<k))return A.a(p,f)
a=p[f];++e
if(!(e<k))return A.a(p,e)
a=a===p[e]&&f<n}else a=t}else a=t}else a=t}else a=t}else a=t}else a=t}else a=t}while(a)
d=258-(n-f)
if(d>g){c.k1=a0
if(d>=q){g=d
break}a=h+d
t=a-1
if(!(t>=0&&t<k))return A.a(p,t)
j=p[t]
if(!(a<k))return A.a(p,a)
i=p[a]
g=d}f=h}a=a0&s
if(!(a>=0&&a<m))return A.a(o,a)
a0=o[a]&65535
if(a0>r){--b
a=b!==0}else a=!1}while(a)
a=c.k2
if(g<=a)return g
return a},
fI(a,b,c){var t,s,r,q,p,o,n=this
if(c!==0){t=n.a
s=t.c
t=t.d
t===$&&A.f()
t=s>=t}else t=!0
if(t)return 0
r=n.a.cK(c)
q=r.gl(0)
if(q===0)return 0
p=r.ei()
o=p.length
if(q>o)q=o
B.f.aH(a,b,b+q,p)
n.e+=q
n.d=A.mR(p,n.d)
return q},
ca(){var t,s=this,r=s.x
r===$&&A.f()
t=s.f
t===$&&A.f()
s.b.bx(t,r)
t=s.w
t===$&&A.f()
s.w=t+r
r=s.x-r
s.x=r
if(r===0)s.w=0},
fi(a){switch(a){case 0:return new A.b2(0,0,0,0,0)
case 1:return new A.b2(4,4,8,4,1)
case 2:return new A.b2(4,5,16,8,1)
case 3:return new A.b2(4,6,32,32,1)
case 4:return new A.b2(4,4,16,16,2)
case 5:return new A.b2(8,16,32,32,2)
case 6:return new A.b2(8,16,128,128,2)
case 7:return new A.b2(8,32,128,256,2)
case 8:return new A.b2(32,128,258,1024,2)
case 9:return new A.b2(32,258,258,4096,2)}return null}}
A.b2.prototype={}
A.jF.prototype={
fg(a3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1=this,a2=a1.a
a2===$&&A.f()
t=a1.c
t===$&&A.f()
s=t.a
r=t.b
q=t.c
p=t.e
for(t=a3.rx,o=t.$flags|0,n=0;n<=15;++n){o&2&&A.q(t)
t[n]=0}m=a3.ry
l=a3.x1
l===$&&A.f()
if(!(l>=0&&l<573))return A.a(m,l)
k=m[l]*2+1
a2.$flags&2&&A.q(a2)
j=a2.length
if(!(k>=0&&k<j))return A.a(a2,k)
a2[k]=0
for(i=l+1,l=s!=null,k=r.length,h=0;i<573;++i){g=m[i]
f=g*2
e=f+1
if(!(e>=0&&e<j))return A.a(a2,e)
d=a2[e]*2+1
if(!(d<j))return A.a(a2,d)
n=a2[d]+1
if(n>p){++h
n=p}a2.$flags&2&&A.q(a2)
a2[e]=n
d=a1.b
d===$&&A.f()
if(g>d)continue
if(!(n<16))return A.a(t,n)
d=t[n]
o&2&&A.q(t)
t[n]=d+1
if(g>=q){d=g-q
if(!(d>=0&&d<k))return A.a(r,d)
c=r[d]}else c=0
if(!(f>=0&&f<j))return A.a(a2,f)
b=a2[f]
f=a3.al
f===$&&A.f()
a3.al=f+b*(n+c)
if(l){f=a3.R
f===$&&A.f()
if(!(e<s.length))return A.a(s,e)
a3.R=f+b*(s[e]+c)}}if(h===0)return
n=p-1
do{a=n
for(;;){if(!(a>=0&&a<16))return A.a(t,a)
l=t[a]
if(!(l===0))break;--a}o&2&&A.q(t)
t[a]=l-1
l=a+1
if(!(l<16))return A.a(t,l)
t[l]=t[l]+2
if(!(p<16))return A.a(t,p)
t[p]=t[p]-1
h-=2}while(h>0)
for(n=p;n!==0;--n){if(!(n>=0))return A.a(t,n)
g=t[n]
while(g!==0){--i
if(!(i>=0&&i<573))return A.a(m,i)
a0=m[i]
o=a1.b
o===$&&A.f()
if(a0>o)continue
o=a0*2
l=o+1
if(!(l>=0&&l<j))return A.a(a2,l)
k=a2[l]
if(k!==n){f=a3.al
f===$&&A.f()
if(!(o>=0&&o<j))return A.a(a2,o)
a3.al=f+(n-k)*a2[o]
a2.$flags&2&&A.q(a2)
a2[l]=n}--g}}},
c_(a0){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b=this,a=b.a
a===$&&A.f()
t=b.c
t===$&&A.f()
s=t.a
r=t.d
a0.to=0
a0.x1=573
for(t=a.length,q=a0.ry,p=q.$flags|0,o=a0.x2,n=o.$flags|0,m=a.$flags|0,l=0,k=-1;l<r;++l){j=l*2
if(!(j<t))return A.a(a,j)
if(a[j]!==0){j=++a0.to
p&2&&A.q(q)
if(!(j>=0&&j<573))return A.a(q,j)
q[j]=l
n&2&&A.q(o)
if(!(l<573))return A.a(o,l)
o[l]=0
k=l}else{++j
m&2&&A.q(a)
if(!(j<t))return A.a(a,j)
a[j]=0}}for(j=s!=null;i=a0.to,i<2;){++i
a0.to=i
if(k<2){++k
h=k}else h=0
p&2&&A.q(q)
if(!(i>=0))return A.a(q,i)
q[i]=h
i=h*2
m&2&&A.q(a)
if(!(i>=0&&i<t))return A.a(a,i)
a[i]=1
n&2&&A.q(o)
if(!(h>=0))return A.a(o,h)
o[h]=0
g=a0.al
g===$&&A.f()
a0.al=g-1
if(j){g=a0.R
g===$&&A.f();++i
if(!(i<s.length))return A.a(s,i)
a0.R=g-s[i]}}b.b=k
for(l=B.c.D(i,2);l>=1;--l)a0.cl(a,l)
h=r
do{l=q[1]
j=a0.to--
if(!(j>=0&&j<573))return A.a(q,j)
j=q[j]
p&2&&A.q(q)
q[1]=j
a0.cl(a,1)
f=q[1]
j=--a0.x1
if(!(j>=0&&j<573))return A.a(q,j)
q[j]=l;--j
a0.x1=j
if(!(j>=0))return A.a(q,j)
q[j]=f
j=h*2
i=l*2
if(!(i>=0&&i<t))return A.a(a,i)
g=a[i]
e=f*2
if(!(e>=0&&e<t))return A.a(a,e)
d=a[e]
m&2&&A.q(a)
if(!(j<t))return A.a(a,j)
a[j]=g+d
if(!(l>=0&&l<573))return A.a(o,l)
d=o[l]
if(!(f>=0&&f<573))return A.a(o,f)
g=o[f]
j=d>g?d:g
n&2&&A.q(o)
if(!(h<573))return A.a(o,h)
o[h]=j+1;++i;++e
if(!(e<t))return A.a(a,e)
a[e]=h
if(!(i<t))return A.a(a,i)
a[i]=h
c=h+1
q[1]=h
a0.cl(a,1)
if(a0.to>=2){h=c
continue}else break}while(!0)
t=--a0.x1
p=q[1]
if(!(t>=0&&t<573))return A.a(q,t)
q[t]=p
b.fg(a0)
A.r0(a,k,a0.rx)}}
A.k2.prototype={}
A.i_.prototype={
gaI(){var t=this.a
if(t==null)return t
t.d===$&&A.f()
return t},
fm(){var t,s,r,q=this
q.w=q.r=0
if(q.gaI()==null)return
t=q.c
if(!(t instanceof A.cP)){q.d=t
q.c=A.iT(B.C,32768)}try{for(;;){s=q.gaI()
r=s.c
s=s.d
s===$&&A.f()
if(!(r<s))break
if(!q.fA())return
q.df(32768)}}finally{q.df(0)
q.c=t
q.d=null}},
df(a){var t,s,r,q,p=this.d
if(p==null)return
t=this.c
s=t.b-a
if(s<(a===0?1:1048576))return
r=t.bW()
p.cT(A.B(r,0,s))
q=A.iT(B.C,2097152)
q.cT(A.B(r,s,null))
this.c=q},
fA(){var t,s,r,q=this,p=q.gaI()
if(p!=null){t=p.c
s=p.d
s===$&&A.f()
s=t>=s
t=s}else t=!0
if(t)return!1
r=q.az(3)
t=(r&1)===0
switch(B.c.T(r,1)){case 0:if(q.fC()===-1)return!1
break
case 1:if(q.da($.pj(),$.pi())===-1)return!1
break
case 2:if(q.fB()===-1)return!1
break
default:return!1}if(!t)q.f=!0
return t},
az(a){var t,s,r,q,p=this
if(a===0)return 0
while(t=p.w,t<a){t=p.gaI()
s=t.c
t=t.d
t===$&&A.f()
if(s>=t)return-1
t=p.gaI()
s=t.b
s.toString
t=t.c++
if(!(t>=0&&t<s.length))return A.a(s,t)
r=s[t]
t=p.r
s=p.w
p.r=(t|B.c.a_(r,s))>>>0
p.w=s+8}s=p.r
q=B.c.a8(1,a)
p.r=B.c.bm(s,a)
p.w=t-a
return(s&q-1)>>>0},
cm(a){var t,s,r,q,p,o,n=this,m=a.a
m===$&&A.f()
t=a.b
while(n.w<t){s=n.gaI()
r=s.c
s=s.d
s===$&&A.f()
if(r>=s)break
s=n.gaI()
r=s.b
r.toString
s=s.c++
if(!(s>=0&&s<r.length))return A.a(r,s)
q=r[s]
s=n.r
r=n.w
n.r=(s|B.c.a_(q,r))>>>0
n.w=r+8}s=n.r
r=(s&B.c.a_(1,t)-1)>>>0
if(!(r<m.length))return A.a(m,r)
p=m[r]
o=p>>>16
if(o===0||o>n.w)return-1
n.r=B.c.bm(s,o)
n.w-=o
return p&65535},
fC(){var t,s,r=this
r.w=r.r=0
t=r.az(16)
if(t!==(r.az(16)^65535)>>>0)return-1
if(t>r.gaI().gl(0))return-1
s=r.gaI().cK(t)
r.c.cU(s)
return 0},
fB(){var t,s,r,q,p,o,n,m,l,k,j,i,h=this,g=h.az(5)
if(g===-1)return-1
g+=257
if(g>286)return-1
t=h.az(5)
if(t===-1)return-1;++t
if(t>32)return-1
s=h.az(4)
if(s===-1)return-1
s+=4
if(s>19)return-1
r=new Uint8Array(19)
for(q=0;q<s;++q){p=h.az(3)
if(p===-1)return-1
o=B.cD[q]
if(!(o<19))return A.a(r,o)
r[o]=p}n=h.dn(r,!0)
if(n==null)return-1
o=g+t
m=new Uint8Array(o)
l=J.dY(B.f.gan(m),0,g)
k=J.dY(B.f.gan(m),g,t)
if(h.eZ(o,n,m)===-1)return-1
j=h.dm(l)
o=j==null
i=o?null:h.dm(k)
if(o||i==null)return-1
return h.da(j,i)},
dn(a,b){var t,s
u.L.a(a)
try{t=A.me(a,b)
return t}catch(s){if(A.a4(s) instanceof A.c)throw s
else throw s}},
dm(a){return this.dn(a,!1)},
da(a,b){var t,s,r,q,p,o,n,m,l,k=this
for(;;){t=k.cm(a)
if(t<0||t>285)return-1
if(t===256)break
if(t<256){k.c.au(t&255)
continue}s=t-257
if(!(s>=0&&s<31))return A.a(B.cH,s)
r=k.az(B.cH[s])
if(r<0)return-1
if(!(s<29))return A.a(B.cF,s)
q=B.cF[s]
p=k.cm(b)
if(p<0||p>29)return-1
if(!(p>=0&&p<30))return A.a(B.aN,p)
o=k.az(B.aN[p])
if(o<0)return-1
n=B.oy[p]+o
if(n<1||n>k.c.b)return-1
k.c.cS(n,q+r)}while(q=k.w,q>=8){k.w=q-8
q=k.gaI()
m=q.c
if(1>=m)q.c=0
else{l=q.d
l===$&&A.f()
if(1<=m-l)q.c=l
else q.c=m-1}}return 0},
eZ(a,b,c){var t,s,r,q,p,o,n,m,l=this
for(t=0,s=0;s<a;){r=l.cm(b)
if(r===-1)return-1
q=0
switch(r){case 16:if(s===0)return-1
p=l.az(2)
if(p===-1)return-1
p+=3
if(s+p>a)return-1
for(o=c.$flags|0;n=p-1,p>0;p=n,s=m){m=s+1
o&2&&A.q(c)
if(!(s>=0&&s<c.length))return A.a(c,s)
c[s]=t}break
case 17:p=l.az(3)
if(p===-1)return-1
p+=3
if(s+p>a)return-1
for(o=c.$flags|0;n=p-1,p>0;p=n,s=m){m=s+1
o&2&&A.q(c)
if(!(s>=0&&s<c.length))return A.a(c,s)
c[s]=0}t=q
break
case 18:p=l.az(7)
if(p===-1)return-1
p+=11
if(s+p>a)return-1
for(o=c.$flags|0;n=p-1,p>0;p=n,s=m){m=s+1
o&2&&A.q(c)
if(!(s>=0&&s<c.length))return A.a(c,s)
c[s]=0}t=q
break
default:if(r<0||r>15)return-1
m=s+1
c.$flags&2&&A.q(c)
if(!(s>=0&&s<c.length))return A.a(c,s)
c[s]=r
s=m
t=r
break}}return 0}}
A.dl.prototype={
O(){return"ByteOrder."+this.b}}
A.fk.prototype={
gl(a){var t=this.b
return t==null?0:t.length-this.c},
ev(a,b){var t,s=this,r=s.b
if(r==null)return A.i0(A.h([],u.t),B.C,null,null)
if(b==null)b=s.c
if(a==null){t=s.d
t===$&&A.f()
a=t-b}return A.i0(r,s.a,a,b)},
ei(){var t,s,r,q,p=this,o=p.b
if(o==null)return new Uint8Array(0)
t=p.gl(0)
s=o.length
r=p.c
q=s-r
if(t<0||t>q)t=q
if(r<0)throw A.b(A.ab(r,0,s,"position",null))
return J.dY(B.f.gan(o),p.b.byteOffset+p.c,t)}}
A.fl.prototype={
cK(a){var t=this,s=t.ev(a,t.c)
t.c=t.c+s.gl(0)
return s}}
A.cP.prototype={
bW(){return J.dY(B.f.gan(this.c),this.c.byteOffset,this.b)},
au(a){var t,s,r=this
if(r.b===r.c.length)r.fb()
t=r.c
s=r.b++
t.$flags&2&&A.q(t)
if(!(s>=0&&s<t.length))return A.a(t,s)
t[s]=a},
bx(a,b){var t,s,r,q,p=this
u.L.a(a)
if(b==null)b=a.length
while(t=p.b,s=t+b,r=p.c,q=r.length,s>q)p.bD(s-q)
B.f.aH(r,t,s,a)
p.b+=b},
cT(a){return this.bx(a,null)},
cU(a){var t,s,r,q,p=this,o=a.gl(0)
while(t=p.b,s=t+o,r=p.c,q=r.length,s>q)p.bD(s-q)
q=a.b
if(q!=null)B.f.aC(r,t,s,q,a.c)
p.b+=o
return},
cS(a,b){var t,s,r,q,p,o,n,m,l,k,j=this
while(t=j.b,s=t+b,r=j.c,q=r.length,s>q)j.bD(s-q)
p=t-a
if(a>=b)B.f.aC(r,t,s,r,p)
else for(o=r.$flags|0,n=p;t<s;t=m,n=l){m=t+1
l=n+1
if(!(n>=0&&n<q))return A.a(r,n)
k=r[n]
o&2&&A.q(r)
if(!(t>=0))return A.a(r,t)
r[t]=k}j.b+=b},
bD(a){var t,s=this.c,r=s.length,q=r+(a==null?1:a),p=r===0?32768:r*2
if(p<q)p=q
t=new Uint8Array(p)
B.f.aH(t,0,this.b,s)
this.c=t},
fb(){return this.bD(null)},
gl(a){return this.b}}
A.eu.prototype={
shm(a){this.a=u.aO.a(a)}}
A.hw.prototype={
eC(a,b,c,d){var t,s,r,q,p,o,n,m,l,k,j,i,h=a.length
if(h>b)throw A.b(B.hy)
A.pP(a)
t=new A.fH(a)
s=A.pX(t)
r=u.S
q=A.z(r)
p=A.pU(t,s,q)
o=A.pT(t,s,p,q)
n=A.pV(t,s,p,q)
m=A.D(p,r)
l=A.D(n,r)
k=A.D(o,u.c)
r=new A.hE(t,s,m,l,k,A.m(r,r),A.m(r,r),A.ex(q,r),A.m(r,u.mA),A.m(r,u.oh))
r.fl()
this.a!==$&&A.aK()
this.a=r
t=k.length
if(t<=65536){r=A.N(k)
r=new A.a3(k,r.k("o(1)").a(new A.hC()),r.k("a3<1>")).gl(0)!==1}else r=!0
if(r)throw A.b(B.ji)
for(j=0;j<t;++j){i=k[j]
r=i.c
if(r===B.t||r===B.k)r=i.ax>h
else r=!1
if(r)throw A.b(B.b6)}},
cN(a,b){var t,s,r,q,p,o=null,n=u.cF,m=A.a6(new A.a3(A.h(a.split("/"),u.s),u.dA.a(new A.hD()),n),n.k("l.E"))
if(m.length===0)return o
n=this.a
n===$&&A.f()
t=n.gaF()
for(s=0;s<m.length;++s,t=p){r=m[s]
n.bp(t)
q=n.y.h(0,t.a)
p=q==null?o:q.h(0,A.dU(r))
if(p==null)return o
if(s===m.length-1)return p.c===B.t?this.ee(p,b):o
r=p.c
if(!(r===B.m||r===B.k))return o}return o},
cM(a){return this.cN(a,null)},
ee(a,b){var t,s=this,r=!0
if(a.c===B.t){t=a.ax
r=t>(b==null?33554432:b)||s.d+t>67108864}if(r)throw A.b(B.j8)
s.d=s.d+a.ax
r=s.a
r===$&&A.f()
return r.cL(a)},
cL(a){return this.ee(a,null)}}
A.hC.prototype={
$1(a){return u.c.a(a).c===B.k},
$S:12}
A.hD.prototype={
$1(a){return A.aC(a).length!==0},
$S:4}
A.hA.prototype={
$1(a){return this.a.getUint16(a,!0)},
$S:1}
A.hB.prototype={
$1(a){return this.a.getUint32(a,!0)},
$S:1}
A.hz.prototype={
$1(a){if(a<0||a>=this.a)throw A.b(B.eo)
return(a+1)*this.b},
$S:1}
A.hx.prototype={
$1(a){var t,s,r=this
if(a===4294967295)return
r.a.$1(a)
if(!r.b.i(0,a))throw A.b(B.fG)
t=r.c
B.a.i(t,a)
s=r.e/4|0
if(t.length>B.c.V(r.d+s-1,s))throw A.b(B.e3)},
$S:22}
A.hy.prototype={
$2(a,b){var t,s,r=A.z(u.S)
for(t=this.b,s=this.a;a!==4294967294;){s.$1(a)
if(a>=t.length||!r.i(0,a)||r.a>b)throw A.b(B.dy)
if(!(a>=0&&a<t.length))return A.a(t,a)
a=t[a]}t=A.a6(r,r.$ti.c)
t.$flags=1
return t},
$S:66}
A.fH.prototype={
gl(a){return this.a.length},
hQ(a,b){if(a<0||b<0||a+b>this.a.length)A.d(A.fN("ByteSource read out of range: offset="+a+" length="+b+" size="+this.a.length))
return A.B(this.a,a,a+b)},
bi(a,b){if(a<0||b<0||a+b>this.a.length)throw A.b(A.fN("ByteSource read out of range: offset="+a+" length="+b+" size="+this.a.length))},
$ipQ:1}
A.cs.prototype={
gl(a){return this.a.length},
cW(a){if(a>this.a.length)throw A.b(A.fN("seek out of range: "+a))
this.b=a},
el(){var t=this.b,s=this.a
if(t>=s.length)throw A.b(A.fN("u8 past end at "+t))
this.b=t+1
return s[t]},
bc(){var t,s,r=this.a,q=this.b,p=r.length
if(!(q<p))return A.a(r,q)
t=r[q]
s=q+1
if(!(s<p))return A.a(r,s)
s=r[s]
this.b=q+2
return(t|s<<8)>>>0},
a2(){var t,s,r,q,p=this.a,o=this.b,n=p.length
if(!(o<n))return A.a(p,o)
t=p[o]
s=o+1
if(!(s<n))return A.a(p,s)
s=p[s]
r=o+2
if(!(r<n))return A.a(p,r)
r=p[r]
q=o+3
if(!(q<n))return A.a(p,q)
q=p[q]
this.b=o+4
return(t|s<<8|r<<16|q<<24)>>>0},
bq(a){var t,s=this.b,r=s+a,q=this.a,p=q.length
if(r>p)throw A.b(A.fN("bytes("+a+") past end at "+s+" (len="+p+")"))
t=A.B(q,s,r)
this.b+=a
return t}}
A.dm.prototype={
gl(a){return this.b},
em(a){this.a.b0(a&255);++this.b},
bd(a){var t=this.a
t.b0(a&255)
t.b0(a>>>8&255)
this.b+=2},
a3(a){var t=this.a
t.b0(a&255)
t.b0(B.c.T(a,8)&255)
t.b0(B.c.T(a,16)&255)
t.b0(B.c.T(a,24)&255)
this.b+=4},
i(a,b){u.L.a(b)
this.a.i(0,b)
this.b=this.b+b.length},
aG(){var t=this.a.aG()
this.b=0
return t}}
A.ct.prototype={
O(){return"CfbfObjectType."+this.b}}
A.aR.prototype={}
A.hE.prototype={
gaF(){return B.a.cF(this.e,new A.hJ())},
cB(a){var t
this.bp(a)
t=this.x.h(0,a.a)
return t==null?B.of:t},
cA(a,b){var t
this.bp(a)
t=this.y.h(0,a.a)
return t==null?null:t.h(0,A.dU(b))},
bp(a){var t,s=a.a,r=!0,q=this.e,p=q.length
if(s<p){t=a.c
if(t===B.m||t===B.k){if(!(s<p))return A.a(q,s)
s=q[s]
s=s.c!==t||s.r!==a.r}else s=r}else s=r
if(s)throw A.b(B.dl)},
fl(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0=this,a1=u.S,a2=A.dC([a0.gaF().a,-1],a1,a1)
a1=u.j
t=A.h([a0.gaF()],a1)
for(s=a0.x,r=u.c,q=a0.y,p=u.N,o=a0.e,n=o.length,m=u.t,l=0;l<t.length;++l){k=t[l]
j=A.h([],a1)
i=A.m(p,r)
h=A.h([k.r],m)
for(g=k.a;f=h.length,f!==0;){if(0>=f)return A.a(h,-1)
e=h.pop()
if(e===4294967295)continue
if(e>=n||a2.v(e))throw A.b(B.df)
a2.j(0,e,g)
if(!(e<n))return A.a(o,e)
d=o[e]
f=d.b
c=A.dU(f)
b=d.c
if(b===B.b1||b===B.k||f.length===0||i.v(c))throw A.b(B.dn)
f=b!==B.m
if(!(!f||b===B.k)&&d.r!==4294967295)throw A.b(B.da)
B.a.i(j,d)
i.j(0,c,d)
if(!f||b===B.k)B.a.i(t,d)
B.a.i(h,d.e)
B.a.i(h,d.f)}a=A.ae(j,!1,r)
a.$flags=3
s.j(0,g,a)
q.j(0,g,A.V(i,p,r))}},
cL(a){var t,s,r,q=this,p=a.a,o=!0,n=q.e,m=n.length
if(p<m){t=a.c
if(!(t!==B.t&&t!==B.k)){if(!(p<m))return A.a(n,p)
o=n[p]
o=o.c!==t||o.at!==a.at||o.ax!==a.ax}}if(o)throw A.b(B.di)
o=a.ax
if(o>q.a.a.length)throw A.b(B.b0)
if(o===0)return new Uint8Array(0)
s=a.c!==B.k&&o<q.b.r
r=q.z
if(r==null)r=q.z=q.ff()
if(!r.q(0,p))p=s&&r.q(0,q.gaF().a)
else p=!0
if(p)throw A.b(B.db)
if(s)return q.fM(a)
return q.dM(a.at,o)},
ff(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g=this,f=u.S,e=A.z(f),d=A.m(f,f)
for(t=g.w.a,t=A.eM(t,t.r,A.u(t).c),s=t.$ti.c;t.t();){r=t.d
d.j(0,r==null?s.a(r):r,-1)}q=A.m(f,f)
p=new A.hF(e)
f=g.a.a.length
t=g.b
o=B.c.V(f,B.c.a8(1,t.b))-1
n=B.c.a8(1,t.c)
m=n>0?B.c.V(f+n-1,n):0
for(f=g.e,s=f.length,t=t.r,r=g.d,l=g.c,k=0;k<s;++k){j=f[k]
i=j.ax
if(i<=0)continue
h=j.c
if(h!==B.k)i=h===B.t&&i>=t
else i=!0
if(i)p.$4(j,l,d,o)
else if(h===B.t)p.$4(j,r,q,m)}return e},
dM(a,b){var t,s,r,q,p,o,n,m,l,k=this,j=k.a,i=j.a,h=i.length
if(b>h)throw A.b(B.b0)
t=B.c.a8(1,k.b.b)
s=k.c
if(A.nh(s,a,k.f,B.c.V(h,t)-1)*t<b)throw A.b(B.d8)
r=new Uint8Array(b)
for(h=s.length,q=a,p=b,o=0;p>0;o=l){n=(q+1)*t
m=p<t?p:t
l=o+m
j.bi(n,m)
B.f.aH(r,o,l,A.B(i,n,n+m))
p-=m
if(!(q>=0&&q<h))return A.a(s,q)
q=s[q]}return r},
fM(a){var t,s,r,q,p,o,n,m,l,k,j,i,h=this,g=h.Q
if(g==null)g=h.Q=h.dM(h.gaF().at,h.gaF().ax)
t=B.c.a8(1,h.b.c)
s=h.d
r=a.at
q=g.length
p=a.ax
if(A.nh(s,r,h.r,B.c.V(q+t-1,t))*t<p)throw A.b(B.d7)
o=new Uint8Array(p)
for(n=s.length,m=0;p>0;m=i){l=r*t
k=p<t?p:t
j=l+k
if(j>q)throw A.b(B.dj)
i=m+k
B.f.aH(o,m,i,A.B(g,l,j))
p-=k
if(!(r>=0&&r<n))return A.a(s,r)
r=s[r]}return o}}
A.hJ.prototype={
$1(a){return u.c.a(a).c===B.k},
$S:12}
A.hF.prototype={
$4(a,b,c,d){var t,s,r,q
u.L.a(b)
u.mV.a(c)
t=a.at
s=a.a
r=b.length
for(;;){if(!(t!==4294967294&&t>=0&&t<d&&t<r))break
q=c.h(0,t)
if(q!=null){if(q!==s){r=this.a
r.i(0,s)
if(q>=0)r.i(0,q)}return}c.j(0,t,s)
if(!(t>=0&&t<r))return A.a(b,t)
t=b[t]}},
$S:70}
A.hH.prototype={
$1(a){if(a===4294967295)return
if(a<0||a>=this.a||!this.b.i(0,a))throw A.b(B.d6)
B.a.i(this.c,a)},
$S:22}
A.hG.prototype={
$1(a){return u.c.a(a).c===B.k},
$S:12}
A.hK.prototype={}
A.U.prototype={
u(a){return"CfbfException: "+this.a}}
A.hL.prototype={
hj(a,b,c,d,e,f){var t,s,r,q,p,o,n,m,l=null
u.L.a(b)
t=A.nl(a)
if(t.length===0)throw A.b(A.au("Stream path must not be empty",l))
s=B.a.hE(t)
r=this.e
q=(t.length!==0?this.dg(B.a.aE(t,"/")):r).d
if(new A.I(q,A.u(q).k("I<1>")).J(0,new A.hR(s)))throw A.b(A.au("Duplicate compound-file entry: "+a,l))
p=new Uint8Array(A.a0(b))
o=new Uint8Array(16)
n=new Uint8Array(8)
m=new A.d_(s,B.t,p,A.m(u.N,u.dt),o,n,new Uint8Array(8))
A.q0(m,c,f,l,l,d,e)
q.j(0,s,m)},
hl(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3=this,b4=4294967294,b5=A.h([new A.cW("Root Entry",B.k,null,b3.a,b3.b,b3.c,b3.d)],u.ee)
A.nk(b3.e,b5,0)
t=u.a
s=A.h([],t)
r=new A.b1(A.h([],t))
q=u.t
p=A.h([],q)
o=new A.hT(s,512)
n=new A.hS(p,64,r)
for(m=b5.length,l=0;l<b5.length;b5.length===m||(0,A.w)(b5),++l){k=b5[l]
if(k.b!==B.t)continue
j=k.c
if(j==null)j=new Uint8Array(0)
if(j.length<4096)n.$2(j,k)
else o.$2(j,k)}i=r.aG()
if(0>=b5.length)return A.a(b5,0)
h=b5[0]
o.$2(i,h)
g=A.nj(p,512)
f=A.q_(b5,512)
e=s.length
m=g.length
d=m===0?0:B.c.D(m+512-1,512)
c=B.c.D(f.length+512-1,512)
for(m=e+d,b=m+c,a=0,a0=0,a1=0;a1<8;++a1,a0=a4,a=a2){a2=B.c.D(b+a+a0+127,128)
a3=a2>109?a2-109:0
a4=a3===0?0:B.c.D(a3+126,127)
if(a2===a&&a4===a0)break}a5=d===0?b4:e
a6=a0===0?b4:b+a
a7=i.length
h.as=a7
if(a7===0){h.Q=4294967294
h.at=0}a7=u.S
a8=A.bJ(a*128,4294967295,!1,a7)
a9=new A.hU(a8)
for(b0=b5.length,l=0;l<b5.length;b5.length===b0||(0,A.w)(b5),++l){k=b5[l]
b1=k.at
if(b1>0)a9.$2(k.Q,b1)}a9.$2(a5,d)
a9.$2(m,c)
for(a1=0;a1<a;++a1)B.a.j(a8,b+a1,4294967293)
b0=a0>0
if(b0)for(a1=0;a1<a0;++a1)B.a.j(a8,a6+a1,4294967292)
q=A.h([],q)
for(a1=0;a1<a;++a1)q.push(b+a1)
t=new A.b1(A.h([],t))
b2=new A.dm(t)
A.q2(b2,a0,a,q,a6,m,a5,d)
for(m=s.length,b=u.L,l=0;l<s.length;s.length===m||(0,A.w)(s),++l){b1=b.a(s[l])
t.i(0,b1)
b2.b=b2.b+b1.length}if(d>0)b2.i(0,A.mc(g,d*512))
b2.i(0,A.mc(f,c*512))
b2.i(0,A.nj(a8,512))
if(b0)b2.i(0,A.pZ(A.bw(q,109,null,a7).hL(0),a6,512))
return b2.aG()},
dg(a){var t,s,r,q,p,o,n,m,l,k=this.e
for(t=A.nl(a),s=t.length,r=0;r<t.length;t.length===s||(0,A.w)(t),++r){q=t[r]
p=k.d
o=A.u(p).k("I<1>")
n=new A.a3(new A.I(p,o),o.k("o(l.E)").a(new A.hN(q)),o.k("a3<l.E>"))
if(!n.gE(0).t())m=q
else{l=n.gE(0)
if(!l.t())A.d(A.bj())
m=l.gA()}k=p.am(m,new A.hO(q))
if(k.b!==B.m)throw A.b(A.mm("Path component "+q+" is not a storage"))}return k}}
A.hR.prototype={
$1(a){return A.mJ(A.aC(a),this.a)===0},
$S:4}
A.hT.prototype={
$2(a,b){var t,s,r,q,p,o,n=a.length
if(n===0){b.Q=4294967294
b.at=b.as=0
return}t=this.a
b.Q=t.length
b.as=n
for(s=this.b,r=0,q=0;r<n;){p=n-r
p=p<s?p:s
o=new Uint8Array(s)
B.f.aC(o,0,p,a,r)
B.a.i(t,o)
r+=p;++q}b.at=q},
$S:25}
A.hS.prototype={
$2(a,b){var t,s,r,q,p,o,n,m=a.length
if(m===0){b.Q=4294967294
b.as=0
return}t=this.a
b.Q=t.length
b.as=m
for(s=this.b,r=this.c,q=0;q<m;q=n){p=m-q
p=p<s?p:s
o=t.length
n=q+p
r.i(0,A.B(a,q,n))
if(p<s)r.i(0,new Uint8Array(s-p))
B.a.i(t,n>=m?4294967294:o+1)}},
$S:25}
A.hU.prototype={
$2(a,b){var t,s,r,q
if(b<=0||a===4294967294)return
for(t=b-1,s=this.a,r=0;r<b;++r){q=a+r
B.a.j(s,q,r===t?4294967294:q+1)}},
$S:29}
A.hN.prototype={
$1(a){return A.mJ(A.aC(a),this.a)===0},
$S:4}
A.hO.prototype={
$0(){return A.o8(this.a)},
$S:95}
A.hP.prototype={
$1(a){return A.aC(a).length!==0},
$S:4}
A.hQ.prototype={
$1(a){A.aC(a)
return a.length>31||B.e.q(a,A.ch("[\\\\:!\\x00]",!0))},
$S:4}
A.hM.prototype={
$2(a,b){var t,s,r,q=this
if(a>b)return 4294967295
t=B.c.T(a+b,1)
s=q.a
if(!(t<s.length))return A.a(s,t)
r=s[t]
s=q.b
if(!(r<s.length))return A.a(s,r)
s[r].shB(q.$2(a,t-1))
if(!(r<s.length))return A.a(s,r)
s[r].shK(q.$2(t+1,b))
if(!(r<s.length))return A.a(s,r)
s[r].z=!0
return r},
$S:2}
A.d_.prototype={}
A.cW.prototype={
shB(a){this.w=A.A(a)},
shK(a){this.x=A.A(a)}}
A.x.prototype={
O(){return"LegacyWordCompatibilityFlag."+this.b}}
A.bl.prototype={
O(){return"LegacyWordCompatibilityBlockKind."+this.b}}
A.cB.prototype={}
A.b7.prototype={
O(){return"LegacyWordCompatibilityIssue."+this.b}}
A.fv.prototype={
eE(a,b,c,d,e,f,g,h){var t
if(d.length<=3){t=A.N(d)
t=new A.X(d,t.k("bl(1)").a(new A.i9()),t.k("X<1,bl>")).aM(0).a!==d.length||a.J(0,b.gho())}else t=!0
if(t)throw A.b(B.fq)}}
A.i9.prototype={
$1(a){return u.oA.a(a).a},
$S:52}
A.d5.prototype={
m(a,b){if(a<0||b<0||a>this.a.byteLength-b)throw A.b(B.b)},
n(a){this.m(a,2)
return this.a.getUint16(a,!0)},
p(a){this.m(a,4)
return this.a.getUint32(a,!0)}}
A.hn.prototype={}
A.kE.prototype={}
A.lF.prototype={
$1(a){var t=this.a+a*this.b,s=this.c
return s.getUint16(t,!0)===42476&&B.aU.q(0,s.getUint16(t+2,!0))},
$S:0}
A.lE.prototype={
er(){var t=this
return function(){var s=0,r=2,q=[],p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a
return function $async$$0(a0,a1,a2){if(a1===1){q.push(a2)
s=r}for(;;)switch(s){case 0:l=0
k=t.e
j=t.c
i=t.f
h=t.r
g=t.b
f=t.w
e=t.x
d=f+e
c=t.y
b=t.a
a=t.d
case 3:n=l
if(typeof n!=="number"){n.S()
s=1
break}if(n<g){n=l
m=j.length
if(typeof n!=="number"){n.S()
s=1
break}m=n<m
n=m}else n=!1
if(!n){s=4
break}if(J.k(l,b.a)||a.q(0,l)){s=5
break}if(B.a.h(j,l)>=4294967292&&B.a.h(j,l)!==4294967294){s=5
break}s=6
return a0.b=A.oH(k,j,l,c,i,d,g,h),1
case 6:case 5:n=l
if(typeof n!=="number"){n.I()
s=1
break}l=n+1
s=3
break
case 4:p=i+b.a*h
o=i
j=k.length
case 7:i=o
if(typeof i!=="number"){i.I()
s=1
break}if(i+f+e>j){s=8
break}if(J.k(o,p)){s=9
break}i=o
if(typeof i!=="number"){i.I()
s=1
break}i+=f
if(i>>>0!==i||i>=j){A.a(k,i)
s=1
break}if(k[i]!==1){i=o
if(typeof i!=="number"){i.I()
s=1
break}i+=f
if(i>>>0!==i||i>=j){A.a(k,i)
s=1
break}i=k[i]!==2}else i=!1
if(i){s=9
break}i=o
h=o
if(typeof h!=="number"){h.I()
s=1
break}s=10
return a0.b=A.B(k,i,h+f+e),1
case 10:case 9:i=o
if(typeof i!=="number"){i.I()
s=1
break}o=i+64
s=7
break
case 8:case 1:return 0
case 2:return a0.c=q.at(-1),3}}}},
$0(){return new A.ck(this.er(),u.er)},
$S:51}
A.lO.prototype={
$1(a){var t,s="\xc4\xc5\xc7\xc9\xd1\xd6\xdc\xe1\xe0\xe2\xe4\xe3\xe5\xe7\xe9\xe8\xea\xeb\xed\xec\xee\xef\xf1\xf3\xf2\xf4\xf6\xf5\xfa\xf9\xfb\xfc\u2020\xb0\xa2\xa3\xa7\u2022\xb6\xdf\xae\xa9\u2122\xb4\xa8\u2260\xc6\xd8\u221e\xb1\u2264\u2265\xa5\xb5\u2202\u2211\u220f\u03c0\u222b\xaa\xba\u03a9\xe6\xf8\xbf\xa1\xac\u221a\u0192\u2248\u2206\xab\xbb\u2026\xa0\xc0\xc3\xd5\u0152\u0153\u2013\u2014\u201c\u201d\u2018\u2019\xf7\u25ca\xff\u0178\u2044\u20ac\u2039\u203a\ufb01\ufb02\u2021\xb7\u201a\u201e\u2030\xc2\xca\xc1\xcb\xc8\xcd\xce\xcf\xcc\xd3\xd4\uf8ff\xd2\xda\xdb\xd9\u0131\u02c6\u02dc\xaf\u02d8\u02d9\u02da\xb8\u02dd\u02db\u02c7"
if(a<128)t=a
else if(this.a){t=a-128
if(!(t<128))return A.a(s,t)
t=s.charCodeAt(t)}else{t=B.aR.h(0,a)
if(t==null)t=a}return t},
$S:1}
A.lN.prototype={
$2(a,b){var t,s,r,q,p=this,o=p.a,n=p.b
o.m(a,b*(n?2:1))
if(n){n=p.c
t=A.h([],u.t)
for(o=o.a,s=0;s<b;++s){r=a+s*2
q=r>o.byteLength-2
if(q)A.d(B.b)
t.push(o.getUint16(r,!0))}o=A.ai(t,0,null)
n.a+=o}else for(o=p.c,n=p.d,t=p.e,r=t.length,s=0;s<b;++s){q=a+s
if(!(q<r))return A.a(t,q)
q=A.L(A.A(n.$1(t[q])))
o.a+=q}},
$S:29}
A.lx.prototype={
$1(a){return this.a.getUint16(a,!0)},
$S:1}
A.ly.prototype={
$1(a){return this.a.getUint32(a,!0)},
$S:1}
A.kD.prototype={
ed(a,b,c){var t,s,r,q,p,o,n,m,l,k,j,i,h,g=new A.a_("")
for(t=this.a,s=t.length,r=!c,q=this.c,p=a;p<b;){if(!(p>=0&&p<s))return A.a(t,p)
o=t[p]
if(o>=32&&o<=126){n=A.L(o)
g.a+=n;++p}else if(o<32){switch(o){case 9:g.a+="\t"
break
case 10:case 12:g.a+="\n"
break
case 13:g.a+=" "
break}++p}else if(o<192){switch(o){case 140:g.a+="\n"
break
case 160:g.a+="\xa0"
break
case 169:case 170:g.a+="-"
break}++p}else if(o<208){m=B.oJ.h(0,o)
n=!0
if(m!=null){l=p+m
if(l<=b){n=l-1
if(!(n>=0&&n<s))return A.a(t,n)
n=t[n]!==o}}if(n){if(c)throw A.b(B.al)
q.i(0,B.a7)
break}if(o===192){n=p+2
if(!(n<s))return A.a(t,n)
n=t[n]
l=p+1
if(!(l<s))return A.a(t,l)
k=A.uc(n,t[l])
if(k==null)q.i(0,B.nl)
else{n=A.L(k)
g.a+=n}}else if(o===193)g.a+="\t"
p+=m}else{n=p+4
if(n>b){if(c)throw A.b(B.al)
break}l=p+1
if(!(l<s))return A.a(t,l)
j=t[l]
l=p+2
if(!(l<s))return A.a(t,l)
l=t[l]
i=p+3
if(!(i<s))return A.a(t,i)
m=(l|t[i]<<8)>>>0
h=n+m
l=!0
if(m>=4)if(h<=b){i=h-1
if(!(i<s))return A.a(t,i)
if(t[i]===o){l=h-2
if(!(l<s))return A.a(t,l)
l=t[l]!==j}}if(l){if(c)throw A.b(B.al)
q.i(0,B.a7)
break}if(o===213&&r)this.fk(n+18,h-4)
else if(o===226)q.i(0,B.a7)
p=h}}t=g.a
return t.charCodeAt(0)==0?t:t},
fk(a,b){var t,s,r=this
if(a>=b)return
try{t=B.e.ej(r.ed(a,b,!0))
if(J.an(t)!==0&&r.d.i(0,t))B.a.i(r.b,t)}catch(s){if(A.a4(s) instanceof A.c)r.c.i(0,B.a7)
else throw s}}}
A.cd.prototype={
O(){return"LegacyWordTextSource."+this.b}}
A.bs.prototype={
O(){return"LegacyWordTextLimitation."+this.b}}
A.cc.prototype={}
A.lX.prototype={
$2(a,b){var t,s,r,q,p,o,n,m,l,k,j,i,h,g
u.Q.a(a)
if(b>63)throw A.b(B.J)
for(t=a.length,s=this.a,r=b+1,q=!this.b,p=0;p<t;++p){if(p!==0)s.a+="\n"
o=a[p]
n=o instanceof A.aa
m=n?o.c:null
if(n){for(n=m.length,l=0;l<n;++l){k=m[l]
if(!q||!k.e.x)s.a+=k.c}continue}n=o instanceof A.aF
j=n?o.c:null
if(n)for(n=j.length,i=0;i<n;++i){if(i!==0)s.a+="\n"
for(h=0;g=j[i].a,h<g.length;++h){if(h!==0)s.a+="\t"
g=g[h]
this.$2(g.b,r)}}}},
$S:13}
A.av.prototype={
O(){return"LegacyWordFileKind."+this.b}}
A.fz.prototype={}
A.cC.prototype={}
A.dA.prototype={}
A.m5.prototype={
$2(a,b){var t,s,r,q,p
u.L.a(a)
t=this.a
s=t.length
r=a.length
if(s<b+r)return!1
for(q=0;q<r;++q){p=b+q
if(!(p<s))return A.a(t,p)
if(t[p]!==a[q])return!1}return!0},
$1(a){return this.$2(a,0)},
$S:47}
A.m4.prototype={
$1(a){return a===0},
$S:0}
A.fB.prototype={}
A.c8.prototype={
O(){return"LegacyWordPageVerticalAlignment."+this.b}}
A.cF.prototype={
O(){return"LegacyWordLineNumberRestart."+this.b}}
A.c5.prototype={
O(){return"LegacyWordDocumentGrid."+this.b}}
A.cH.prototype={
O(){return"LegacyWordNoteRestart."+this.b}}
A.ig.prototype={}
A.ei.prototype={}
A.iF.prototype={}
A.c7.prototype={}
A.bm.prototype={}
A.bn.prototype={
gl(a){return this.c}}
A.b8.prototype={
O(){return"LegacyWordImageFormat."+this.b}}
A.ie.prototype={}
A.cE.prototype={
gcI(){var t,s=this,r=s.r
if(r===$){t=s.b===B.I?A.uQ(s.c):null
s.r!==$&&A.mY()
r=s.r=t}return r},
geb(){var t=this.b,s=!0
if(t!==B.B)if(t!==B.G)if(t!==B.H)if(!(t===B.I&&this.gcI()!=null))if(t===B.v||t===B.w){t=this.f
t=(t==null?null:t.f)===!0}else t=!1
else t=s
else t=s
else t=s
else t=s
return t}}
A.ej.prototype={}
A.ee.prototype={}
A.cI.prototype={}
A.dz.prototype={}
A.fw.prototype={}
A.ef.prototype={}
A.em.prototype={}
A.c3.prototype={
O(){return"LegacyWordArtifactKind."+this.b}}
A.bG.prototype={}
A.a8.prototype={}
A.fy.prototype={}
A.hW.prototype={}
A.h5.prototype={
bB(a){if(a<0||a>this.e-this.b)throw A.b(B.hF)},
au(a){this.bB(1)
this.ez(a)},
bx(a,b){u.L.a(a)
this.bB(b==null?a.length:b)
this.eA(a,b)},
cT(a){return this.bx(a,null)},
cU(a){this.bB(a.gl(0))
this.eB(a)},
cS(a,b){this.bB(b)
if(a<=0||a>this.b)throw A.b(B.hZ)
this.ey(a,b)}}
A.lv.prototype={
$3(a,b,c){return B.j.bT(this.a.B(a)*10*b/c)},
$S:19}
A.lD.prototype={
$1(a){return u.eI.a(a).a===1574},
$S:63}
A.bV.prototype={}
A.he.prototype={}
A.lz.prototype={
$0(){var t,s=this.a,r=!1
if(s.a===8){t=s.c
if(t!=null){r=s.b
r=r!=null&&t!==0&&r!==0}}return r?new A.bt(0,0,Math.abs(s.c),Math.abs(s.b)):null},
$S:65}
A.cY.prototype={
gl(a){return this.a.length},
m(a,b){var t=!0
if(a>=0){t=this.a.length
t=a>t||b>t-a}if(t)throw A.b(B.h)},
n(a){this.m(a,2)
return this.b.getUint16(a,!0)},
F(a){this.m(a,2)
return this.b.getInt16(a,!0)},
p(a){this.m(a,4)
return this.b.getUint32(a,!0)},
B(a){this.m(a,4)
return this.b.getInt32(a,!0)}}
A.dK.prototype={}
A.dQ.prototype={}
A.cZ.prototype={}
A.cX.prototype={}
A.eO.prototype={}
A.ci.prototype={
scC(a){this.fx=u.m8.a(a)},
sbw(a){this.fy=u.bd.a(a)}}
A.hd.prototype={
gcb(){var t,s,r,q=this,p=q.x
if(p===$){t=u.S
s=A.ns(q.b.d,null,t)
r=A.nR(null,null,t)
r.C(0,s)
q.x!==$&&A.mY()
q.x=r
p=r}return p},
hF(){var t,s,r,q,p,o,n,m,l,k,j,i=this,h=i.c===B.v,g=h?B.pb:B.pz,f=A.z(u.S)
for(p=i.b.a,o=p.length,n=i.f,m=0;m<p.length;p.length===o||(0,A.w)(p),++m){l=p[m].a
if(!g.q(0,l))k=!(n&&B.pA.q(0,l))
else k=!1
if(k)f.i(0,l)}if(f.a!==0){h=A.a6(f,f.$ti.c)
B.a.bz(h)
return new A.dK(null,h)}try{t=i.hg()
f=i.d
i.a4('<svg xmlns="http://www.w3.org/2000/svg" viewBox="'+t.a+" "+t.b+" "+(f.c-f.a)+" "+(f.d-f.b)+'" overflow="hidden">')
for(f=p.length,o=i.a.a,m=0;m<p.length;p.length===f||(0,A.w)(p),++m){s=p[m]
i.at=s.a
n=A.B(o,s.b,s.b+s.c)
r=new A.cY(n,A.y(n))
if(h)i.f5(s.a,r)
else i.hd(s.a,r)}if(i.ch)throw A.b(B.pY)
if(!((i.cy||i.dx)&&!i.cx))h=i.dx&&!i.dy
else h=!0
if(h)throw A.b(B.pZ)
i.a4("</svg>")
h=i.r.a
return new A.dK(h.charCodeAt(0)==0?h:h,B.aa)}catch(j){h=A.a4(j)
if(h instanceof A.dQ){q=h
return new A.dK(null,A.h([q.a],u.t))}else throw j}},
hg(){var t,s,r,q,p,o,n,m=this
if(m.f&&m.a.p(0)===2596720087)for(t=m.b.a,s=t.length,r=0;r<t.length;t.length===s||(0,A.w)(t),++r){q=t[r]
p=q.a
if(p===523&&q.c>=10){t=m.a
s=q.b
p=s+8
o=!0
o=t.a.length
o=p>o||2>o-p
if(o)A.d(B.h)
o=t.b
n=m.d
if(o.getInt16(p,!0)===n.a){s+=6
p=!0
t=t.a.length
t=s>t||2>t-s
if(t)A.d(B.h)
t=o.getInt16(s,!0)===n.b}else t=!1
if(t)return B.cN
break}if(!B.pf.q(0,p))break}t=m.d
return new A.v(t.a,t.b)},
G(){return A.d(new A.dQ(this.at))},
a4(a){var t=this,s=a.length,r=t.Q
if(s>t.e-r)throw A.b(B.jM)
t.Q=r+s
t.r.a+=a},
H(a){var t,s
A.mH(a)
if(!isFinite(a)||Math.abs(a)>1e12)throw A.b(B.id)
if(a===0)return"0"
t=B.j.hN(a,6)
s=A.ch("\\.?0+$",!0)
A.nP(0,0,t.length,"startIndex")
return A.uL(t,s,"",0)},
bC(a){if(a>16777215)this.G()
return new A.X(A.h([a&255,a>>>8&255,a>>>16&255],u.t),u.nJ.a(new A.jL()),u.k5).ba(0).toUpperCase()},
ce(){var t,s,r,q,p,o,n,m=this.z,l=m.z===1,k=l?1:m.c/m.a,j=l?1:m.d/m.b,i=m.fy
l=i.length
if(0>=l)return A.a(i,0)
t=i[0]
if(1>=l)return A.a(i,1)
s=i[1]
if(2>=l)return A.a(i,2)
r=i[2]
if(3>=l)return A.a(i,3)
q=i[3]
if(4>=l)return A.a(i,4)
p=i[4]
o=m.e
n=m.r
if(5>=l)return A.a(i,5)
return A.h([k*t,j*s,k*r,j*q,k*(p-o)+n,j*(i[5]-m.f)+m.w],u.x)},
c5(a,b,c,d){var t,s,r,q,p,o,n,m,l,k=this,j=k.z
if(j.at)return
t=j.fx
t=t==null?null:t.length===0
if(t===!0)return
s=j.ax
r=j.ay
q=j.fr
j=q!=null
if(j)k.a4('<g clip-path="url(#emfClip'+A.E(q)+')">')
t=k.ce()
p=A.N(t)
p=new A.X(t,p.k("p(1)").a(k.gdC()),p.k("X<1,p>")).aE(0," ")
t=c&&!r.b?"#"+r.a:"none"
o=k.z.Q
n=!d||s.c?"none":"#"+s.a
m=s.b
l=m===0
m=k.H(l?1:m)
l=l?' vector-effect="non-scaling-stroke"':""
k.a4("<"+a+" "+b+' transform="matrix('+p+')" fill="'+t+'" fill-rule="'+o+'" stroke="'+n+'" stroke-width="'+m+'" stroke-linecap="round" stroke-linejoin="round"'+l+"/>")
if(j)k.a4("</g>")
j=k.cx
if(!(c&&!r.b))t=d&&!s.c
else t=!0
k.cx=B.bt.by(j,t)},
bk(a,b,c){return this.c5(a,b,c,!0)},
f9(a,b){return this.c5(a,b,!1,!0)},
b4(){var t=this.ce(),s=A.N(t)
return new A.X(t,s.k("p(1)").a(this.gdC()),s.k("X<1,p>")).aE(0," ")},
bg(a){var t=this.ax,s=this.Q,r=t.a
if(a.length>this.e-s-r.length)throw A.b(B.jX)
t.a=r+a},
dX(){var t,s=this,r=s.ax
if(r==null||s.ch||s.ay!==s.b4())s.G()
s.ay=s.ax=null
t=r.a
return t.charCodeAt(0)==0?t:t},
eV(a6,a7){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1=this,a2=a1.ce(),a3=a1.z,a4=a3.fx,a5=!0
if(a6.a.length>=24)if(a2[1]===0)if(a2[2]===0)a3=a3.fr!=null&&a4==null
else a3=a5
else a3=a5
else a3=a5
if(a3)a1.G()
t=a2[0]*a6.B(8)+a2[4]
s=a2[0]*a6.B(16)+a2[4]
r=a2[3]*a6.B(12)+a2[5]
q=a2[3]*a6.B(20)+a2[5]
a3=Math.min(t,s)
a5=Math.min(r,q)
p=Math.max(t,s)
a5=[Math.max(r,q),a3,p,a5]
if(a4==null){a3=a1.d
o=A.h([new A.by([a3.d,a3.a,a3.c,a3.b])],u.jy)}else o=a4
a3=u.jy
n=A.h([],a3)
for(p=o.length,m=!a7,l=0;l<o.length;o.length===p||(0,A.w)(o),++l){k=o[l]
j=k.a
i=Math.max(j[1],a5[1])
h=Math.max(j[3],a5[3])
g=Math.min(j[2],a5[2])
f=Math.min(j[0],a5[0])
e=g>i&&f>h?new A.by([f,i,g,h]):null
if(m){if(e!=null)B.a.i(n,e)}else if(e==null)B.a.i(n,k)
else{d=A.h([],a3)
c=j[3]
b=e.a
a=b[3]
if(c<a)d.push(new A.by([a,j[1],j[2],c]))
c=b[0]
a=j[0]
if(c<a)d.push(new A.by([a,j[1],j[2],c]))
c=j[1]
a=b[1]
if(c<a){a0=b[3]
d.push(new A.by([b[0],c,a,a0]))}c=b[2]
j=j[2]
if(c<j){a=b[3]
d.push(new A.by([b[0],c,j,a]))}B.a.C(n,d)}if(n.length>128)a1.G()}a1.z.scC(n)
if(n.length===0){a1.z.fr=null
return}a3=++a1.db
a1.a4('<defs><clipPath id="emfClip'+a3+'">')
for(a5=n.length,l=0;l<n.length;n.length===a5||(0,A.w)(n),++l){p=n[l].a
a1.a4('<rect x="'+a1.H(p[1])+'" y="'+a1.H(p[3])+'" width="'+a1.H(p[2]-p[1])+'" height="'+a1.H(p[0]-p[3])+'"/>')}a1.a4("</clipPath></defs>")
a1.z.fr=a3},
h8(b2){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0=this,b1=null
b2.m(0,80)
t=b2.p(48)
s=b2.p(52)
r=b2.p(56)
q=b2.p(60)
if(t<80||s!==40||r<t+s||b2.p(64)!==0||b2.p(68)!==13369376)b0.G()
b2.m(t,s)
b2.m(r,q)
p=b2.B(t+4)
o=b2.B(t+8)
n=b2.n(t+14)
m=b2.B(32)
l=b2.B(40)
k=b2.B(72)
j=b2.B(76)
i=!0
if(b2.p(t)===40)if(b2.n(t+12)===1)if(b2.p(t+16)===0)i=n!==24&&n!==32||m<0||b2.B(36)!==0||l<=0||o<=0||b2.B(44)!==o||m>=p||m+l>p+3||p*o>4194304||k<=0||j<=0
if(i)b0.G()
h=Math.min(l,p-m)
g=n/8|0
f=(p*g+3&4294967292)>>>0
if(f*o!==q)b0.G()
i=b0.z.fx
i=i==null?b1:i.length===0
if(i===!0)return
i=h*3+1
e=i*o
d=new Uint8Array(e)
for(c=b2.a,b=c.length,a=o-1,a0=m*g,a1=0;a1<o;++a1){a2=r+(a-a1)*f+a0
a3=a1*i+1
for(a4=0;a4<h;++a4,a3=a5){a5=a3+1
a6=a2+2
if(!(a6>=0&&a6<b))return A.a(c,a6)
a6=c[a6]
if(!(a3>=0&&a3<e))return A.a(d,a3)
d[a3]=a6
a3=a5+1
a6=a2+1
if(!(a6>=0&&a6<b))return A.a(c,a6)
a6=c[a6]
if(!(a5>=0&&a5<e))return A.a(d,a5)
d[a5]=a6
a5=a3+1
if(!(a2>=0&&a2<b))return A.a(c,a2)
a6=c[a2]
if(!(a3>=0&&a3<e))return A.a(d,a3)
d[a3]=a6
a2+=g}}a7=new A.b1(A.h([],u.a))
a7.i(0,B.cE)
i=new A.jN(a7)
a8=new DataView(new ArrayBuffer(13))
a8.setUint32(0,h,!1)
a8.setUint32(4,o,!1)
a8.setUint8(8,8)
a8.setUint8(9,2)
i.$2("IHDR",J.m9(B.aT.gan(a8)))
u.L.a(d)
e=d.length
a3=A.iT(B.ai,e<32768?e+64:b1)
B.d2.ht(A.i0(d,B.C,b1,b1),a3,3,!1,15)
i.$2("IDAT",a3.bW())
i.$2("IEND",B.aa)
a9=b0.z.fr
i=a9!=null
if(i)b0.a4('<g clip-path="url(#emfClip'+A.E(a9)+')">')
if(B.c.D(a7.gl(0)+2,3)*4>b0.e-b0.Q)b0.G()
e=b2.B(24)
c=b2.B(28)
b=b0.b4()
a=u.fn.k("aX.S").a(a7.aG())
b0.a4('<image x="'+e+'" y="'+c+'" width="'+k+'" height="'+j+'" preserveAspectRatio="none" transform="matrix('+b+')" href="data:image/png;base64,'+B.aW.gbP().b1(a)+'"/>')
if(i)b0.a4("</g>")
b0.cx=!0},
eQ(a){var t,s,r,q,p,o,n,m,l,k=this,j=a.p(8)
if(j<28||j>a.a.length-12||a.p(12)!==1128875079||a.p(16)!==1073741828)k.G()
t=a.p(36)
if(t===0||t>B.c.D(j-28,16))k.G()
s=28+t*16
for(r=a.b,q=a.a.length,p=0;p<t;++p){o=40+p*16
n=o+8
if(n>q||4>q-n)A.d(B.h)
m=r.getUint32(n,!0)
n=o+12
if(n>q||4>q-n)A.d(B.h)
l=r.getUint32(n,!0)
if(B.c.L(l,4)!==0||l<s||l>j||m>j-l)k.G()}k.cy=!0},
f6(a){var t,s,r,q,p,o,n,m,l,k,j,i=this,h=a.p(8)
if(h<4||h>a.a.length-12)i.G()
t=a.p(12)
if(t===1128875079)i.eQ(a)
else if(t===726027589){s=12+h
if(h<16)i.G()
for(r=a.b,q=a.a.length,p=16;p<s;){o=s-p
if(o<12||i.dy)i.G()
if(p<0||p>q||2>q-p)A.d(B.h)
n=r.getUint16(p,!0)
m=p+2
if(m<0||m>q||2>q-m)A.d(B.h)
l=r.getUint16(m,!0)
m=p+4
if(m<0||m>q||4>q-m)A.d(B.h)
k=r.getUint32(m,!0)
A:{if(16385===n){m=16
break A}if(16386===n||16388===n||16414===n||16417===n||16418===n||16420===n){m=0
break A}if(16426===n){m=24
break A}if(16432===n){m=4
break A}m=-1
break A}j=!0
if(m>=0)if(k===12+m)if(k<=o){o=p+8
if(o<0||o>q||4>q-o)A.d(B.h)
o=r.getUint32(o,!0)!==m}else o=j
else o=j
else o=j
if(o)i.G()
if(n===16385){if(i.dx||l!==1)i.G()
i.dx=!0}else{if(!i.dx)i.G()
if(n===16386)i.dy=!0}p+=k}}else if(t!==1380406093||!i.dx||i.dy)i.G()},
dz(a,b,c){var t,s=this
if(s.ch){if(c&&!s.CW)s.bg("M"+s.H(s.z.x)+" "+s.H(s.z.y))
t=c?"L":"M"
s.bg(t+s.H(a)+" "+s.H(b))
s.CW=!0}else if(c)s.f9("path",'d="M'+s.H(s.z.x)+" "+s.H(s.z.y)+"L"+s.H(a)+" "+s.H(b)+'"')
t=s.z
t.x=a
t.y=b},
d1(a,b,c,d,e,f,g){var t,s,r,q,p,o=this
if(c<a||d<b)return
t=c-a
s=d-b
if(g)o.bk("ellipse",'cx="'+o.H((a+c)/2)+'" cy="'+o.H((b+d)/2)+'" rx="'+o.H(t/2)+'" ry="'+o.H(s/2)+'"',!0)
else{r=o.H(a)
q=o.H(b)
t=o.H(t)
s=o.H(s)
if(f==null)p=""
else{p=o.H(Math.abs(f)/2)
e.toString
p=' rx="'+p+'" ry="'+o.H(Math.abs(e)/2)+'"'}o.bk("rect",'x="'+r+'" y="'+q+'" width="'+t+'" height="'+s+'"'+p,!0)}},
dJ(a,b,c,d){var t,s,r,q,p,o=this
u.nE.a(a)
if(a.length===0)return
t=new A.a_("")
if(d){if(!o.ch||!o.CW){s="M"+o.H(o.z.x)+" "+o.H(o.z.y)
t.a=s}else s=""
r=0}else{s="M"+o.H(B.a.gY(a).a)+" "+o.H(B.a.gY(a).b)
t.a=s
r=1}if(b)while(r+2<a.length){s+="C"
t.a=s
for(q=r+3;r<q;++r){if(!(r>=0&&r<a.length))return A.a(a,r)
s=o.H(a[r].a)
if(!(r<a.length))return A.a(a,r)
s=s+" "+o.H(a[r].b)+" "
s=t.a+=s}}else for(;r<a.length;++r){s=o.H(a[r].a)
if(!(r<a.length))return A.a(a,r)
s="L"+s+" "+o.H(a[r].b)
s=t.a+=s}if(c)s=t.a=s+"Z"
if(o.ch){o.bg(s.charCodeAt(0)==0?s:s)
o.CW=!c}else o.bk("path",'d="'+t.u(0)+'"',c)
if(d&&r>0){s=o.z
p=r-1
if(!(p>=0&&p<a.length))return A.a(a,p)
p=a[p]
s.x=p.a
s.y=p.b}},
fD(a,b){return this.dJ(a,!1,b,!1)},
cY(a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2=this
if(a5<=a3||a6<=a4)a2.G()
t=(a3+a5)/2
s=(a4+a6)/2
r=(a5-a3)/2
q=(a6-a4)/2
p=(a7-t)/r
o=(a8-s)/q
n=(a9-t)/r
m=(b0-s)/q
if(!(p===0&&o===0))l=n===0&&m===0
else l=!0
if(l)a2.G()
k=Math.sqrt(p*p+o*o)
j=Math.sqrt(n*n+m*m)
i=t+r*p/k
h=s+q*o/k
g=t+r*n/j
f=s+q*m/j
e=Math.atan2(o,p)
d=Math.atan2(m,n)
l=a2.z
c=l.as
b=c?1:0
a=B.j.L(c?d-e:e-d,6.283185307179586)
a0=a===0
if(a0)c=b2||a7!==a9||a8!==b0
else c=!1
if(c)a2.G()
a1=new A.a_("")
if(b3){l="M"+a2.H(l.x)+" "+a2.H(a2.z.y)+"L"
a1.a=l}else l=""
if(!b3)l=a1.a=l+"M"
a1.a=l+(a2.H(i)+" "+a2.H(h))
l=new A.jK(a2,a1,r,q,b)
if(a0){l.$3(2*t-i,2*s-h,0)
l.$3(i,h,0)}else l.$3(g,f,a>3.141592653589793?1:0)
if(b2&&!a0){l="L"+a2.H(t)+" "+a2.H(s)
a1.a+=l}l=!b2
if(!l||b1)a1.a+="Z"
c=a1.u(0)
l=!l||b1
a2.bk("path",'d="'+c+'"',l)
if(b3){l=a2.z
l.x=g
l.y=f}},
eT(a,b,c,d,e,f,g,h,i,j){return this.cY(a,b,c,d,e,f,g,h,i,j,!1)},
cn(a,b,c,d){var t,s,r,q,p,o,n=this.as
if(c>1e5-n||c>B.c.V(a.a.length-b,d*2))throw A.b(B.ew)
a.m(b,c*d*2)
this.as=n+c
n=A.h([],u.fU)
for(t=a.b,s=d===2,r=a.a.length,q=0;q<c;++q){if(s){p=b+q*4
if(p>r||2>r-p)A.d(B.h)
p=t.getInt16(p,!0)}else{p=b+q*8
if(p>r||4>r-p)A.d(B.h)
p=t.getInt32(p,!0)}if(s){o=b+q*4+2
if(o>r||2>r-o)A.d(B.h)
o=t.getInt16(o,!0)}else{o=b+q*8+4
if(o>r||4>r-o)A.d(B.h)
o=t.getInt32(o,!0)}n.push(new A.v(p,o))}return n},
dA(a,b,c,a0,a1,a2,a3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f=this,e=a0===2,d=e?a.n(c):a.p(c)
if(d>16384||d>B.c.V(a.a.length-a1,a0))throw A.b(B.iI)
t=d*a0
a.m(a1,t)
s=A.h([],u.t)
for(r=a.b,q=a.a.length,p=0,o=0;o<d;++o){n=a1+o*a0
if(e){if(n>q||2>q-n)A.d(B.h)
m=r.getUint16(n,!0)}else{if(n>q||4>q-n)A.d(B.h)
m=r.getUint32(n,!0)}if(m<2||m>1e5-f.as-p)throw A.b(B.hA)
B.a.i(s,m)
p+=m}if(a2!=null&&p!==a2)throw A.b(B.k3)
l=a1+t
a.m(l,p*a3*2)
if(a0===4&&a3===4&&p>16384)f.G()
k=f.cn(a,l,p,a3)
j=new A.a_("")
for(e=s.length,i=0,h=0;t=s.length,h<t;s.length===e||(0,A.w)(s),++h){m=s[h]
for(o=0;o<m;++o,++i){if(!(i>=0&&i<k.length))return A.a(k,i)
g=k[i]
t=o===0?"M":"L"
t=t+f.H(g.a)+" "+f.H(g.b)
j.a+=t}if(b)j.a+="Z"}if(t!==0)if(f.ch){e=j.a
f.bg(e.charCodeAt(0)==0?e:e)
f.CW=!b}else f.bk("path",'d="'+j.u(0)+'"',b)},
fs(a,b,c,d,e,f){return this.dA(a,b,c,d,e,null,f)},
dw(a){if(a!==1&&a!==8)this.G()
this.z.z=a},
di(a,b,c){var t=this.z
if(t.z===1)return
if(a===0||b===0)throw A.b(B.i6)
if(c){t.c=a
t.d=b}else{t.a=a
t.b=b}},
dE(a,b,c,d){var t=this.z
if(d){t.r=a+(c?t.r:0)
t.w=b+(c?t.w:0)}else{t.e=a+(c?t.e:0)
t.f=b+(c?t.f:0)}},
fv(a,b,c){return this.dE(a,b,!1,c)},
dR(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0=this.y
if(a0.length>=64)throw A.b(B.jT)
t=this.z
s=t.a
r=t.b
q=t.c
p=t.d
o=t.e
n=t.f
m=t.r
l=t.w
k=t.x
j=t.y
i=t.z
h=t.Q
g=t.as
f=t.at
e=t.ax
d=t.ay
c=t.ch
b=t.CW
a=t.cy
B.a.i(a0,new A.ci(s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,t.cx,a,t.db,t.dx,t.dy,t.fr,t.fx,t.fy))},
dQ(a){var t,s,r=this,q=a<0?r.y.length+a:a-1
if(a===0||q<0||q>=r.y.length)throw A.b(B.iu)
t=r.y
s=t.length
if(!(q>=0&&q<s))return A.a(t,q)
r.z=t[q]
B.a.aL(t,q,s)},
b5(a,b){var t=this,s=t.c
if(a<(s===B.v?1:0)||a>=t.b.d||t.w.v(a))throw A.b(B.f9)
t.w.j(0,a,b)
if(s===B.w)t.gcb().Z(0,a)},
cc(){var t=this.gcb()
if(t.d==null)throw A.b(B.i5)
return t.gY(0)},
dT(a,b){var t,s,r=this
if(b&&a===13){t=r.z
t.dy=t.ch=null
return}if(b){switch(a){case 0:t=B.cQ
break
case 4:t=B.pU
break
case 5:t=B.pT
break
case 6:t=B.pW
break
case 7:t=B.cR
break
case 8:t=B.pV
break
default:t=null
break}if(t==null)r.G()
s=t}else{s=r.w.h(0,a)
if(s==null)throw A.b(B.hw)}if(s instanceof A.cZ){t=r.z
t.ax=s
t.db=b?null:a}if(s instanceof A.cX){t=r.z
t.ay=s
t.dx=b?null:a}if(s instanceof A.eO){t=r.z
t.ch=s
t.dy=a}},
h1(a){return this.dT(a,!1)},
dc(a){var t=this,s=t.z
if(s.db===a||s.dx===a||s.dy===a||B.a.J(t.y,new A.jM(a)))throw A.b(B.jj)
if(t.w.Z(0,a)==null)throw A.b(B.hG)
if(t.c===B.w){s=t.gcb()
s.bf(s.$ti.c.a(a))}},
dH(a,b,c){if(a!==0&&a!==5)this.G()
if(b<0||b>1e6)throw A.b(B.fU)
return new A.cZ(this.bC(c),b,a===5)},
d2(a,b){if(a!==0&&a!==1)this.G()
return new A.cX(this.bC(b),a===1)},
dk(a){var t,s=a===1
if(!s&&a!==2)throw A.b(B.ht)
t=this.z
t.Q=s?"evenodd":"nonzero"},
bK(a,b){var t,s,r,q,p=A.h([],u.x)
for(t=a.b,s=a.a.length,r=0;r<6;++r){q=b+r*4
if(q>s||4>s-q)A.d(B.h)
p.push(t.getFloat32(q,!0))}t=u.aN
p=A.a6(new A.X(p,u.jY.a(new A.jO()),t),t.k("W.E"))
return p},
dB(a,b){var t,s,r,q,p,o,n,m,l,k,j,i=u.bd
i.a(a)
i.a(b)
i=a.length
if(0>=i)return A.a(a,0)
t=a[0]
s=b.length
if(0>=s)return A.a(b,0)
r=b[0]
if(2>=i)return A.a(a,2)
q=a[2]
if(1>=s)return A.a(b,1)
p=b[1]
o=a[1]
if(3>=i)return A.a(a,3)
n=a[3]
if(2>=s)return A.a(b,2)
m=b[2]
if(3>=s)return A.a(b,3)
l=b[3]
if(4>=s)return A.a(b,4)
k=b[4]
if(5>=s)return A.a(b,5)
s=b[5]
if(4>=i)return A.a(a,4)
j=a[4]
if(5>=i)return A.a(a,5)
return A.h([t*r+q*p,o*r+n*p,t*m+q*l,o*m+n*l,t*k+q*s+j,o*k+n*s+a[5]],u.x)},
f5(a,b){var t,s,r,q,p,o,n,m,l,k,j,i=this,h=null
if(i.ch&&!B.pp.q(0,a))i.G()
switch(a){case 1:case 14:return
case 9:case 11:i.di(b.B(8),b.B(12),a===11)
break
case 10:case 12:i.fv(b.B(8),b.B(12),a===12)
break
case 13:b.m(8,8)
break
case 17:i.dw(b.B(8))
break
case 18:t=b.p(8)
if(!B.ad.q(0,t))i.G()
i.z.cx=t
break
case 19:i.dk(b.p(8))
break
case 20:if(b.p(8)!==13)i.G()
break
case 21:b.m(8,4)
break
case 22:i.z.CW=b.p(8)
break
case 24:i.z.cy=b.p(8)
break
case 25:b.m(8,4)
break
case 27:case 54:i.dz(b.B(8),b.B(12),a===54)
break
case 29:case 30:i.eV(b,a===29)
break
case 33:i.dR()
break
case 34:i.dQ(b.B(8))
break
case 35:i.z.sbw(i.bK(b,8))
break
case 36:t=b.p(32)
if(t===1)i.z.sbw(B.ct)
else if(t===2)i.z.sbw(i.dB(i.bK(b,8),i.z.fy))
else if(t===3){s=i.z
s.sbw(i.dB(s.fy,i.bK(b,8)))}else if(t===4)i.z.sbw(i.bK(b,8))
else i.G()
break
case 37:r=b.p(8)
i.dT(r&2147483647,(r&2147483648)>>>0!==0)
break
case 38:i.b5(b.p(8),i.dH(b.p(12),b.B(16),b.p(24)))
break
case 39:b.m(8,16)
i.b5(b.p(8),i.d2(b.p(12),b.p(16)))
break
case 40:i.dc(b.p(8))
break
case 42:case 43:case 44:s=b.B(8)
q=b.B(12)
p=b.B(16)
o=b.B(20)
n=a===44
m=n?b.B(24):h
n=n?b.B(28):h
i.d1(s,q,p,o,n,m,a===42)
break
case 45:case 46:case 47:case 55:i.cY(b.B(8),b.B(12),b.B(16),b.B(20),b.B(24),b.B(28),b.B(32),b.B(36),a===46,a===47,a===55)
break
case 57:l=b.p(8)
if(l!==1&&l!==2)throw A.b(B.il)
i.z.as=l===2
break
case 59:i.ch=!0
i.CW=!1
i.ay=i.b4()
i.ax=new A.a_("")
break
case 60:if(!i.ch)i.G()
i.ch=!1
break
case 61:if(!i.ch||!i.CW)i.G()
i.bg("Z")
i.CW=!1
break
case 62:case 64:b.m(8,16)
k=i.dX()
if(k.length!==0)i.c5("path",'d="'+k+'"',a!==64,a!==62)
break
case 67:if(b.p(8)!==5)i.G()
k=i.dX()
s=++i.db
i.a4('<defs><clipPath id="emfClip'+s+'"><path d="'+k+'" clip-rule="'+i.z.Q+'" transform="matrix('+i.b4()+')"/></clipPath></defs>')
q=i.z
q.fr=s
q.scC(h)
break
case 68:i.ax=null
i.ch=!1
i.ay=null
break
case 70:i.f6(b)
break
case 75:if(b.p(8)!==0||b.p(12)!==5)i.G()
s=i.z
s.fr=null
s.scC(h)
break
case 81:i.h8(b)
break
case 82:i.f7(b)
break
case 84:i.f8(b)
break
case 2:case 3:case 4:case 5:case 6:case 85:case 86:case 87:case 88:case 89:s=a>=85
j=s?a-83:a
q=b.p(24)
q=i.cn(b,28,q,s?2:4)
s=j===2||j===5
p=j===5||j===6
i.dJ(q,s,j===3,p)
break
case 7:case 8:case 90:case 91:s=a>=90?2:4
q=a===8||a===91
i.dA(b,q,24,4,32,b.p(28),s)
break
default:i.G()}},
f7(a){var t,s,r,q,p,o,n,m,l,k,j
a.m(0,104)
t=A.h([],u.t)
for(s=a.b,r=a.a,q=r.length,p=40;p<104;p+=2){if(p>q||2>q-p)A.d(B.h)
o=s.getUint16(p,!0)
if(o===0)break
B.a.i(t,o)}n=A.ai(t,0,null)
m=-a.B(12)
l=a.B(28)
a.m(35,1)
if(35>=q)return A.a(r,35)
k=r[35]
j=!1
if(t.length<32){s=A.ch("^[A-Za-z0-9 ._-]+$",!0)
if(s.b.test(n)){if(m>0)if(m<=1e6)if(l>=0)if(l<=900)if(B.c.L(l,100)===0)if(a.B(16)===0)if(a.B(20)===0)if(a.B(24)===0){a.m(32,1)
if(r[32]===0){a.m(33,1)
if(r[33]===0){a.m(34,1)
if(r[34]===0)s=k===0||k===1
else s=j}else s=j}else s=j}else s=j
else s=j
else s=j
else s=j
else s=j
else s=j
else s=j
else s=j
j=s}}switch(n.toLowerCase()){case"arial":s=B.j.bT(m*1854/2048)
break
case"calibri":s=B.j.bT(m*1950/2048)
break
default:s=null
break}r=a.p(8)
this.b5(r,new A.eO(n,j?m:0,l,k,s))},
f8(a){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c=this,b=a.a.length
if(b<76)c.G()
t=c.z.ch
s=a.p(44)
r=a.p(48)
q=a.p(72)
p=c.z
switch(p.CW){case 0:o=t==null?null:t.e
break
case 24:o=0
break
default:o=null
break}if(t==null||t.b===0||o==null||p.cx!==1||a.p(52)!==0||!B.ad.q(0,a.p(24))||s>4096)c.G()
if(s===0)return
p=!0
if(r>=76)if((r&1)!==1)if(q>=76)if(B.c.L(q,4)===0)p=r<q+4*s&&q<r+2*s
if(p)c.G()
a.m(r,s*2)
a.m(q,s*4)
p=c.z
n=p.fx
n=n==null?null:n.length===0
if(n===!0)return
m=p.fr
p=m!=null
if(p)c.a4('<g clip-path="url(#emfClip'+A.E(m)+')">')
n=c.z.cy
l=c.bC(n>>>24===2?n&16777215:n)
n=c.b4()
k=t.a
j=t.b
i=t.c
if(i===0)i=400
c.a4('<g transform="matrix('+n+')" font-family="'+k+'" font-size="'+j+'" font-weight="'+i+'" fill="#'+l+'">')
h=a.B(36)
for(n=a.b,o=a.B(40)+o,g=0;g<s;++g){k=r+g*2
if(k>b||2>b-k)A.d(B.h)
f=n.getUint16(k,!0)
if(!(f>=32&&f<=126))k=f>=160&&f<=591
else k=!0
if(!k)c.G()
if(f!==32&&f!==160){e=A.L(f)
d=B.bs.c4(e,0,e.length)
e=d==null?e:d
c.a4('<text x="'+h+'" y="'+o+'">'+e+"</text>")
c.cx=!0}k=q+g*4
if(k>b||4>b-k)A.d(B.h)
h+=n.getInt32(k,!0)}c.a4("</g>")
if(p)c.a4("</g>")},
he(a){var t,s,r,q,p,o,n,m,l,k,j
a.m(6,18)
t=a.a
s=t.length
r=Math.min(s,56)
q=24
for(;;){p=q<r
if(p){if(!(q<s))return A.a(t,q)
o=t[q]!==0}else o=!1
if(!o)break;++q}n=A.ai(t,24,q)
m=-a.F(6)
l=a.F(14)
a.m(19,1)
if(19>=s)return A.a(t,19)
k=t[19]
j=!1
if(p){s=A.ch("^[A-Za-z0-9 ._-]+$",!0)
if(s.b.test(n)){if(m>0)if(l>=0)if(l<=900)if(B.c.L(l,100)===0)if(a.F(8)===0)if(a.F(10)===0)if(a.F(12)===0){a.m(16,1)
if(t[16]===0){a.m(17,1)
if(t[17]===0){a.m(18,1)
if(t[18]===0)t=k===0||k===238
else t=j}else t=j}else t=j}else t=j
else t=j
else t=j
else t=j
else t=j
else t=j
else t=j
j=t}}t=this.cc()
this.b5(t,new A.eO(n,j?m:0,l,k,null))},
hf(a3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b=this,a=b.z.ch,a0=a3.F(10),a1=a3.n(12),a2=!0
if(a!=null)if(a.b!==0){a2=b.z
a2=a2.CW!==24||a2.cx!==1||a1!==4||a0<0||a0>4096}if(a2)b.G()
t=22+((a0+1&4294967294)>>>0)
a2=a3.a
s=a2.length
if(s!==t+a0*2)b.G()
r=a3.F(14)
q=a3.F(16)
p=a3.F(18)-r
o=a3.F(20)-q
if(p<=0||o<=0||a0===0)return
n=++b.db
m=b.z.cy
l=b.bC(m>>>24===2?m&16777215:m)
m=b.b4()
n=""+n
k=a.a
j=a.b
i=a.c
if(i===0)i=400
b.a4('<g transform="matrix('+m+')"><defs><clipPath id="wmfTextClip'+n+'"><rect x="'+r+'" y="'+q+'" width="'+p+'" height="'+o+'"/></clipPath></defs><g clip-path="url(#wmfTextClip'+n+')" font-family="'+k+'" font-size="'+j+'" font-weight="'+i+'" fill="#'+l+'">')
h=a3.F(8)
g=a3.F(6)
for(n=a3.b,m=a.d===238,k=g,f=0;f<a0;++f){j=22+f
if(j>s||1>s-j)A.d(B.h)
if(!(j<s))return A.a(a2,j)
e=a2[j]
j=!0
if(e>=32){i=e>=127
if(!(i&&e<160))j=m&&i}if(j)b.G()
if(e!==32){d=A.L(e)
c=B.bs.c4(d,0,d.length)
d=c==null?d:c
b.a4('<text x="'+h+'" y="'+k+'">'+d+"</text>")}j=t+f*2
if(j>s||2>s-j)A.d(B.h)
h+=n.getInt16(j,!0)}b.a4("</g></g>")
b.cx=!0},
hd(a,b){var t,s,r,q,p,o,n,m,l,k,j=this
switch(a){case 0:return
case 30:j.dR()
break
case 295:j.dQ(b.F(6))
break
case 258:t=b.n(6)
if(!B.ad.q(0,t))j.G()
j.z.cx=t
break
case 259:j.dw(b.F(6))
break
case 260:t=b.n(6)
if(t!==13)s=!(j.f&&t===11)
else s=!1
if(s)j.G()
j.z.at=t===11
break
case 262:j.dk(b.n(6))
break
case 263:b.m(6,2)
break
case 1574:r=b.n(6)
q=b.n(8)
if(!B.pj.q(0,r)||b.a.length!==10+q+(q&1))j.G()
break
case 513:b.m(6,4)
break
case 521:j.z.cy=b.p(6)
break
case 523:case 525:case 527:case 529:s=b.F(8)
p=b.F(6)
o=a===525||a===529
j.dE(s,p,a===527||a===529,o)
break
case 524:case 526:j.di(b.F(8),b.F(6),a===526)
break
case 531:case 532:j.dz(b.F(8),b.F(6),a===531)
break
case 762:j.b5(j.cc(),j.dH(b.n(6),b.F(8),b.p(12)))
break
case 764:b.m(6,8)
j.b5(j.cc(),j.d2(b.n(6),b.p(8)))
break
case 763:j.he(b)
break
case 301:j.h1(b.n(6))
break
case 302:j.z.CW=b.n(6)
break
case 496:j.dc(b.n(6))
break
case 804:case 805:j.fD(j.cn(b,8,b.n(6),2),a===804)
break
case 1336:j.fs(b,!0,6,2,8,2)
break
case 1048:case 1051:case 1564:s=a===1564
n=s?10:6
p=b.F(n+6)
o=b.F(n+4)
m=b.F(n+2)
l=b.F(n)
k=s?b.F(8):null
s=s?b.F(6):null
j.d1(p,o,m,l,s,k,a===1048)
break
case 2071:case 2074:case 2096:j.eT(b.F(20),b.F(18),b.F(16),b.F(14),b.F(12),b.F(10),b.F(8),b.F(6),a===2096,a===2074)
break
case 2610:j.hf(b)
break
default:j.G()}}}
A.jL.prototype={
$1(a){return B.e.bb(B.c.aX(A.A(a),16),2,"0")},
$S:6}
A.jN.prototype={
$2(a,b){var t,s,r
u.L.a(b)
t=new A.c_(a)
s=this.a
r=new DataView(new ArrayBuffer(4))
r.setUint32(0,b.length,!1)
s.i(0,J.m9(B.aT.gan(r)))
s.i(0,t)
s.i(0,b)
r=new DataView(new ArrayBuffer(4))
r.setUint32(0,A.mR(b,A.mR(t,0)),!1)
s.i(0,J.m9(B.aT.gan(r)))},
$S:77}
A.jK.prototype={
$3(a,b,c){var t=this,s=t.b,r=t.a
r="A"+r.H(t.c)+" "+r.H(t.d)+" 0 "+c+" "+t.e+" "+r.H(a)+" "+r.H(b)
s.a+=r
return null},
$S:78}
A.jM.prototype={
$1(a){var t
u.mB.a(a)
t=this.a
return a.db===t||a.dx===t||a.dy===t},
$S:81}
A.jO.prototype={
$1(a){A.oF(a)
if(!isFinite(a)||Math.abs(a)>1e6)throw A.b(B.fH)
return a},
$S:96}
A.iv.prototype={
eH(a){var t,s,r,q,p,o,n,m,l,k
if(a.length>2e4)throw A.b(B.k1)
t=A.h([],u.n)
for(s=a.length,r=0;r<a.length;a.length===s||(0,A.w)(a),++r){q=a[r]
p=q.e
o=q.c
n=!0
if(o>=0){m=q.d
if(m>o+1)if(p!=null)n=p<=o||p>=m-1
else n=!1}if(n)throw A.b(B.fD)
n=q.Q||p==null?q.d:p+1
B.a.i(t,new A.v(o+1,n))}B.a.ac(t,new A.iw())
for(s=t.length,o=this.a,r=0;r<t.length;t.length===s||(0,A.w)(t),++r){l=t[r]
if(o.length!==0&&B.a.gK(o).b>=l.a){if(0>=o.length)return A.a(o,-1)
k=o.pop()
n=k.b
m=l.b
n=n>m?n:m
B.a.i(o,new A.v(k.a,n))}else B.a.i(o,l)}},
eo(a){var t,s,r,q,p=this.a,o=p.length
for(t=o,s=0;s<t;){r=B.c.D(s+t,2)
if(!(r<o))return A.a(p,r)
q=p[r]
if(a<q.a)t=r
else if(a>=q.b)s=r+1
else return!1}return!0}}
A.iw.prototype={
$2(a,b){var t=u.k
return B.c.U(t.a(a).a,t.a(b).a)},
$S:14}
A.m0.prototype={
$1$3(a,b,c,d){var t=d.k("0?")
t.a(b)
t.a(c)
if(b==null)t=this.a.Q.a.q(0,a)?null:c
else t=b
return t},
$3(a,b,c){return this.$1$3(a,b,c,u.z)},
$S:102}
A.m1.prototype={
$3(a,b,c){var t
if(!b)t=!this.a.Q.a.q(0,a)&&c
else t=!0
return t},
$S:33}
A.m2.prototype={
$1(a){var t=this.a.Q.a.q(0,a)
return!t},
$S:34}
A.m3.prototype={
$1(a){var t=a.z
return t==null?a.y:t.a},
$S:17}
A.m_.prototype={
$1(a){var t=a.z
return t==null?a.y:t.b},
$S:17}
A.ih.prototype={
eF(b0){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8=this,a9=b0.length
if(a9>4096)throw A.b(B.bg)
t=u.fi
s=A.m(t,u.iU)
r=A.z(t)
q=A.m(u.w,u.g_)
for(t=a8.a,p=a8.b,o=u.S,n=u.cp,m=a8.c,l=0;k=b0.length,l<k;b0.length===a9||(0,A.w)(b0),++l){j=b0[l]
k=j.a
i=!0
if(k>0)if(k<=2147483647)if(!t.v(k)){i=j.e.length
i=i===0||i>9}if(i)throw A.b(B.ff)
h=A.m(o,n)
for(i=j.e,g=i.length,f=j.d,e=j.b,d=0;d<g;++d){c=i[d]
b=c.a
a=!0
if(b<=8)if(!h.v(b)){a0=c.e
if(a0>=0)if(a0<=32767)if(c.c.length<=1033){a=c.w
if(a!=null)a=a>b
else a=!1}}if(a)throw A.b(B.f7)
m.am(c,new A.ii(c))
h.j(0,b,c)
if(!f.v(b)){a1=new A.v(new A.v(!0,e),b)
a=c.e
a0=c.w
b=a0==null?b:a0
a0=c.b
a0=a0!=="bullet"&&a0!=="none"
a2=new A.az(a,b,a0)
a3=s.am(a1,new A.ij(a2))
if(!(a3.$s===a2.$s&&J.k(a3.a,a)&&J.k(a3.b,b)&&J.k(a3.c,a0)))r.i(0,a1)}}for(i=f.gaO(),i=i.gE(i);i.t();){g=i.gA()
if(h.v(g.a)){g=g.b
g=g<0||g>32767}else g=!0
if(g)throw A.b(B.dI)}t.j(0,k,j)
p.j(0,k,A.V(h,o,n))
J.aW(q.am(new A.v(!0,e),new A.ik()),j)}for(a9=u.u,l=0;l<b0.length;b0.length===k||(0,A.w)(b0),++l){j=b0[l]
a4=j.c
if(a4==null)continue
a5=t.h(0,a4)
p=!0
if(a5!=null)if(a5.a!==j.a)if(a5.c==null)if(a5.b===j.b){n=j.d
if(!n.gai(n)){n=a5.d
if(!n.gai(n)){n=a5.e
m=n.length
i=j.e
g=i.length
if(m===g){a6=A.h(new Array(m),a9)
for(a7=0;a7<m;++a7){p=n[a7]
if(!(a7<g))return A.a(i,a7)
a6[a7]=p===i[a7]}p=!B.a.ae(a6,new A.il())}}}}if(p)throw A.b(B.fJ)}for(a9=new A.cN(q,q.r,q.e,q.$ti.k("cN<2>")),t=a8.d;a9.t();){p=a9.d
n=J.am(p)
if(n.gl(p)>1&&n.J(p,new A.im()))t.C(0,n.bu(p,new A.io(),o))}for(a9=b0.length,p=a8.e,l=0;l<b0.length;b0.length===a9||(0,A.w)(b0),++l){j=b0[l]
for(o=j.e,n=o.length,m=j.b,k=j.a,d=0;d<n;++d){c=o[d]
i=c.a
if(r.q(0,new A.v(new A.v(!0,m),i))){t.i(0,k)
p.i(0,new A.v(k,i))}}}},
hI(c0){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8=this,b9=null
u.Q.a(c0)
t=A.h([],u.il)
new A.it(new A.is(b8),t).$2(c0,0)
B.a.ac(t,new A.ip())
s=A.m(u.dR,u.ai)
r=A.m(u.w,u.L)
q=u.S
p=A.m(q,u.mY)
o=A.m(u.b,u.fe)
for(n=b8.c,m=u.I,l=u.N,k=b8.d,j=b8.a,i=b8.b,h=b8.e,g=0;g<t.length;++g){f=t[g].b
e=f.d
d=e.ay
d.toString
c=Math.abs(d)
b=e.ch
if(b==null)b=0
a=j.h(0,c)
a0=i.h(0,c)
a1=a0==null?b9:a0.h(0,b)
if(a==null||a1==null){o.j(0,f,b9)
continue}a2=new A.v(!0,a.b)
a3=r.am(a2,new A.iq())
e=a.d
a4=e.h(0,b)
d=a4==null
a5=new A.az(a2,b,!d||h.q(0,new A.v(c,b))?c:0)
a6=s.h(0,a5)
a7=a1.w
if(a7==null)a7=b
a8=a6==null
if(!a8)for(a9=J.am(a3),b0=a6.b,a8=!1,b1=0;b1<a7;++b1)if(a9.h(a3,b1)>b0)a8=!0
a9=a1.b
if(!(a9!=="bullet"&&a9!=="none"))b2=b9
else if(a8){d=d?a1.e:a4
b2=d}else{d=a6.a+1
b2=d}if(b2!=null)s.j(0,a5,new A.h_(b2,g))
J.dj(a3,b,g)
b3=p.am(c,new A.ir())
b4=A.m(q,m)
b5=A.m(q,l)
for(b1=0;b1<=b;++b1){b6=a0.h(0,b1)
if(b6==null)continue
b7=b3.h(0,b1)
d=b1===b
if(d)b0=b2
else{b0=b7==null?b9:b7.a
if(b0==null){b0=b6.b
if(b0==="none"||b0==="bullet")b0=b9
else{b0=e.h(0,b1)
if(b0==null)b0=b6.e}}}b4.j(0,b1,b0)
if(d)d=a9
else{d=b7==null?b9:b7.b
if(d==null)d=b6.b}b5.j(0,b1,d)}b3.j(0,b,new A.v(b2,a9))
e=n.h(0,a1)
e.toString
o.j(0,f,new A.fD(a1,e,A.V(b4,q,m),A.V(b5,q,l),k.q(0,c)))}return o}}
A.ii.prototype={
$0(){var t=new A.dw()
t.eG(this.a)
return t},
$S:36}
A.ij.prototype={
$0(){return this.a},
$S:37}
A.ik.prototype={
$0(){return A.h([],u.m7)},
$S:38}
A.il.prototype={
$1(a){return A.mG(a)},
$S:20}
A.im.prototype={
$1(a){var t=u.H.a(a).d
return t.gai(t)},
$S:40}
A.io.prototype={
$1(a){return u.H.a(a).a},
$S:41}
A.is.prototype={
$0(){if(++this.a.f>2e5)throw A.b(B.bg)},
$S:7}
A.it.prototype={
$2(a,b){var t,s,r,q,p,o,n,m,l,k,j,i
u.Q.a(a)
if(b>63)throw A.b(B.J)
for(t=J.at(a),s=this.a,r=b+1,q=this.b;t.t();){p=t.gA()
s.$0()
if(p instanceof A.aa){o=p.d.ay
if(o!=null&&o!==0)B.a.i(q,new A.v(q.length,p))
continue}if(p instanceof A.aF)for(p=p.c,o=p.length,n=0;n<o;++n){m=p[n]
s.$0()
for(l=m.a,k=l.length,j=0;j<k;++j){i=l[j]
s.$0()
this.$2(i.b,r)}}}},
$S:13}
A.ip.prototype={
$2(a,b){var t,s=u.iN
s.a(a)
s.a(b)
t=B.c.U(a.b.a,b.b.a)
return t===0?B.c.U(a.a,b.a):t},
$S:43}
A.iq.prototype={
$0(){return A.bJ(9,-1,!1,u.S)},
$S:44}
A.ir.prototype={
$0(){return A.m(u.S,u.os)},
$S:45}
A.fD.prototype={
hA(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e=this,d=new A.a_(""),c=new A.iD(d),b=e.c.a
b===$&&A.f()
t=b.length
s=e.b
r=s.r
q=e.e
p=s.c
o=p.length
n=e.f
s=s.a
m=0
l=0
for(;l<t;++l){k=b[l]
c.$1(B.e.ak(p,m,k))
j=k+1
if(!(j>=0&&j<o))return A.a(p,j)
i=p.charCodeAt(j)-49
h=n.h(0,i)
if(h==null||i>s)return null
g=q.h(0,i)
if(h==="none"||h==="bullet")f=""
else if(g==null)f=null
else{j=A.tJ(g,r&&h!=="decimalZero"?"decimal":h)
f=j}if(f==null)return null
c.$1(f)
m=k+2}c.$1(B.e.bA(p,m))
b=d.a
return b.charCodeAt(0)==0?b:b}}
A.iD.prototype={
$1(a){var t=this.a,s=t.a
if(a.length>4096-s.length)throw A.b(B.f_)
t.a=s+a},
$S:46}
A.dw.prototype={
eG(a){var t,s,r,q,p,o,n,m,l,k,j,i=this,h=a.d,g=A.h([],u.t)
for(t=a.c,s=t.length,r=0;q=r+1,q<s;r=q){if(!(r<s))return A.a(t,r)
if(t.charCodeAt(r)===37&&t.charCodeAt(q)>=49&&t.charCodeAt(q)<=57)B.a.i(g,r)}p=h.length
o=a.a
n=!0
if(p<=o+1)if(p<=9)if(s-p<=1024)n=a.b==="bullet"&&p!==0
if(n)throw A.b(B.dN)
for(m=-2,l=0;l<p;++l,m=r){r=h[l]
n=!0
if(r>=m+2)if(r>=0){k=r+1
if(k<s){if(!(r>=0&&r<s))return A.a(t,r)
if(t.charCodeAt(r)===37){if(!(k>=0&&k<s))return A.a(t,k)
j=t.charCodeAt(k)>=49&&t.charCodeAt(k)<=57}else j=!1
if(j){if(!(k>=0&&k<s))return A.a(t,k)
n=t.charCodeAt(k)-49>o}}}if(n)throw A.b(B.iL)}t=u.L.a(A.D(h,u.S))
i.a!==$&&A.aK()
i.a=t
s=g.length
i.b!==$&&A.aK()
i.b=s===t.length}}
A.h_.prototype={}
A.bt.prototype={}
A.dx.prototype={}
A.b9.prototype={}
A.eh.prototype={}
A.fA.prototype={}
A.ix.prototype={}
A.iy.prototype={}
A.iz.prototype={}
A.mi.prototype={}
A.iA.prototype={}
A.ek.prototype={
ag(a,b){var t=this
if(b==null)return!1
return b instanceof A.ek&&t.a==b.a&&J.k(t.b,b.b)&&t.c==b.c&&t.d==b.d&&t.e==b.e&&t.f==b.f},
gX(a){var t=this
return A.cf(t.a,t.b,t.c,t.d,t.e,t.f,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d)}}
A.m6.prototype={
$4(a,b,c,d){var t
if(a!=null)t=a<b||a>c
else t=!1
if(t)throw A.b(A.e4("Invalid Word section "+d+".",null,null))},
$S:32}
A.Q.prototype={
O(){return"LegacyWordWarning."+this.b}}
A.bE.prototype={
O(){return"LegacyWordAlignment."+this.b}}
A.dB.prototype={
O(){return"LegacyWordVerticalAlignment."+this.b}}
A.bH.prototype={
O(){return"LegacyWordSectionBreak."+this.b}}
A.id.prototype={}
A.ib.prototype={}
A.eg.prototype={}
A.aq.prototype={
O(){return"LegacyWordStoryKind."+this.b}}
A.cD.prototype={
O(){return"LegacyWordHeaderFooterType."+this.b}}
A.aZ.prototype={}
A.dv.prototype={}
A.du.prototype={}
A.i8.prototype={}
A.ce.prototype={}
A.aM.prototype={}
A.cy.prototype={}
A.fx.prototype={}
A.c6.prototype={}
A.ia.prototype={}
A.cG.prototype={
O(){return"LegacyWordListSuffix."+this.b}}
A.a2.prototype={
O(){return"LegacyWordNumberingCharacterProperty."+this.b}}
A.aY.prototype={}
A.bF.prototype={}
A.ao.prototype={}
A.aa.prototype={}
A.aF.prototype={}
A.aU.prototype={}
A.iI.prototype={}
A.fF.prototype={}
A.br.prototype={
ghk(){return this.b},
geu(){var t=this.w
return t==null?this.x.a:t}}
A.bo.prototype={
O(){return"LegacyWordTabAlignment."+this.b}}
A.bp.prototype={
O(){return"LegacyWordTabLeader."+this.b}}
A.bq.prototype={}
A.ap.prototype={
O(){return"LegacyWordBorderSide."+this.b}}
A.bk.prototype={}
A.cJ.prototype={}
A.fE.prototype={
gea(){var t,s,r=this.b,q=!0
if(r>=0)if(r<=65535){t=this.a
s=t.length
if(s!==0)if(s<=256){q=this.c
q=q<0||q>65535
q=q||new A.dG(t).J(0,new A.iG())}}if(q)throw A.b(B.k5)
return B.e.bb(B.c.aX(r,16),4,"0").toUpperCase()},
ag(a,b){if(b==null)return!1
return b instanceof A.fE&&this.a===b.a&&this.b===b.b&&this.c===b.c},
gX(a){return A.cf(this.a,this.b,this.c,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d)}}
A.iG.prototype={
$1(a){var t
A.A(a)
if(a>=32)t=a>=55296&&a<=57343||a===65534||a===65535
else t=!0
return t},
$S:0}
A.c9.prototype={}
A.fu.prototype={
ag(a,b){var t=this
if(b==null)return!1
return b instanceof A.fu&&J.k(t.a,b.a)&&t.b.ag(0,b.b)&&t.c===b.c&&t.d===b.d},
gX(a){var t=this
return A.cf(t.a,t.b,t.c,t.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d)}}
A.iB.prototype={}
A.iu.prototype={}
A.iC.prototype={}
A.el.prototype={
ag(a,b){if(b==null)return!1
return b instanceof A.el&&this.a==b.a&&this.b==b.b&&this.c==b.c},
gX(a){return A.cf(this.a,this.b,this.c,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d,B.d)}}
A.cA.prototype={
ag(a,b){var t=this
if(b==null)return!1
return b instanceof A.cA&&t.a===b.a&&t.b===b.b&&t.c===b.c&&t.d==b.d&&t.e===b.e&&t.f===b.f&&t.r===b.r&&t.w===b.w&&t.x===b.x&&t.y==b.y&&J.k(t.z,b.z)&&t.Q==b.Q&&t.as===b.as&&t.at==b.at&&t.ax==b.ax&&t.ay===b.ay&&t.ch==b.ch&&t.CW==b.CW},
gX(a){var t=this
return A.cf(t.a,t.b,t.c,t.d,t.e,t.f,t.r,t.w,t.x,t.y,t.z,t.Q,t.as,t.at,t.ax,t.ay,t.ch,t.CW)}}
A.fC.prototype={}
A.dy.prototype={}
A.iE.prototype={}
A.ad.prototype={
O(){return"LegacyWordTableCondition."+this.b}}
A.aG.prototype={
O(){return"LegacyWordTableBorderSide."+this.b}}
A.cz.prototype={
O(){return"LegacyWordCellAlignment."+this.b}}
A.cK.prototype={
O(){return"LegacyWordTableAnchor."+this.b}}
A.iH.prototype={}
A.c4.prototype={
O(){return"LegacyWordCellTextDirection."+this.b}}
A.cb.prototype={
O(){return"LegacyWordTableWidthUnit."+this.b}}
A.iJ.prototype={}
A.aw.prototype={
gcJ(){var t,s=this.d
if(s==null)s=null
else{t=this.e
if((t==null?null:t.a)===B.cd)s=!1}return s}}
A.O.prototype={
O(){return"LegacyWordTableParagraphProperty."+this.b}}
A.Z.prototype={
O(){return"LegacyWordTableCharacterProperty."+this.b}}
A.fG.prototype={}
A.ca.prototype={}
A.M.prototype={
gl(a){return this.a.length},
m(a,b){if(a<0||b<0||a>this.a.length-b)throw A.b(B.b)},
n(a){this.m(a,2)
return this.b.getUint16(a,!0)},
F(a){this.m(a,2)
return this.b.getInt16(a,!0)},
p(a){this.m(a,4)
return this.b.getUint32(a,!0)},
B(a){this.m(a,4)
return this.b.getInt32(a,!0)},
N(a,b,c){this.m(b,c)
return A.B(this.a,b,b+c)}}
A.hf.prototype={
br(a){var t=this.d?1:2
return this.c+(a-this.a)*t}}
A.jg.prototype={
eK(b9){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7=this,b8=A.ne(b9)
b7.a!==$&&A.aK()
b7.a=b8
t=b8.cN("WordDocument",67108864)
if(t==null||t.length<32)throw A.b(B.bn)
s=new A.M(t,A.y(t))
b7.b=s
if(s.n(0)!==42476)throw A.b(B.b4)
s=b7.b.n(2)
b7.d!==$&&A.aK()
b7.d=s
if(!B.aU.q(0,s))throw A.b(B.au)
r=b7.b.n(10)
if((r&33024)!==0)throw A.b(B.Y)
if(b7.b.n(32)!==14||b7.b.n(62)!==22)throw A.b(B.hn)
q=b7.b.p(64)
if(q!==0){s=b7.b.N(0,0,q)
b7.b=new A.M(s,A.y(s))}else b7.ax=!0
s=b7.b.p(76)
b7.e!==$&&A.aK()
b7.e=s
if(s>4194304)throw A.b(B.K)
p=A.h([],u.t)
for(o=[4,5,7,8,9,10],n=o.length,m=0;m<n;++m){l=o[m]
k=b7.b
j=64+l*4
i=j>k.a.length-4
if(i)A.d(B.b)
p.push(k.b.getUint32(j,!0))}u.L.a(p)
b7.Q!==$&&A.aK()
b7.Q=p
o=u.S
n=B.a.bs(p,s,new A.jh(),o)
b7.f!==$&&A.aK()
b7.f=n
if(n>8388608||B.a.J(p,new A.ji()))throw A.b(B.aw)
k=b7.b.n(152)
b7.z!==$&&A.aK()
b7.z=k
if(k<34||k>183)throw A.b(B.bf)
b7.b.m(154,k*8)
h=b8.cM((r&512)!==0?"1Table":"0Table")
if(h==null)throw A.b(B.bp)
b8=A.y(h)
b7.c!==$&&A.aK()
k=b7.c=new A.M(h,b8)
g=b7.a6(31)
f=g.a
e=g.b
if(e!==0){if(e<84)throw A.b(B.dO)
k.m(f,1)
j=h.length
if(!(f<j))return A.a(h,f)
b7.r=(h[f]&1)!==0
d=k.n(f+10)
if(d!==0)b7.w=d
i=f+5
k.m(i,1)
if(!(i<j))return A.a(h,i)
k.n(f+14)
k.n(f+16)
b7.x=new A.id()
b7.y=A.rn(b7,f,e)}if(n===0)return
c=b7.a6(33)
b=c.a
a=b+c.b
n=b7.at
j=a-3
i=h.length
a0=i-1
a1=i-2
for(;;){if(b<a){if(b>=0)a2=b>a0
else a2=!0
if(a2)A.d(B.b)
if(!(b>=0&&b<i))return A.a(h,b)
a2=h[b]===1}else a2=!1
if(!a2)break
if(b>j)throw A.b(B.ao)
a2=b+1
if(a2>=0)a3=a2>a1
else a3=!0
if(a3)A.d(B.b)
a4=b8.getUint16(a2,!0)
if(a4>a-b-3||n.length>=32768)throw A.b(B.ec)
a2=b+3
if(a2>=0)a3=a2>i-a4
else a3=!0
if(a3)A.d(B.b)
B.a.i(n,A.B(h,a2,a2+a4))
b+=3+a4}if(b<=a-5){k.m(b,1)
if(!(b>=0&&b<i))return A.a(h,b)
j=h[b]!==2}else j=!0
if(j)throw A.b(B.av)
a5=k.p(b+1)
b+=5
if(a5<16||B.c.L(a5-4,12)!==0||a5!==a-b)throw A.b(B.at)
a4=B.c.D(a5-4,12)
if(a4>1e5||k.p(b)!==0)throw A.b(B.aq)
a6=b+(a4+1)*4
for(k=b7.as,i-=4,l=0;l<a4;l=a8){j=b+l*4
if(j>=0)a0=j>i
else a0=!0
if(a0)A.d(B.b)
a7=b8.getUint32(j,!0)
a8=l+1
j=b+a8*4
if(j>=0)a0=j>i
else a0=!0
if(a0)A.d(B.b)
a9=b8.getUint32(j,!0)
if(a9<=a7||a9>2147483647)throw A.b(B.ap)
j=a6+l*8
a0=j+2
if(a0>=0)a2=a0>i
else a2=!0
if(a2)A.d(B.b)
b0=b8.getUint32(a0,!0)
if((b0&2147483648)>>>0!==0)throw A.b(B.b8)
b1=(b0&1073741824)!==0
b2=b0&1073741823
if(b1&&(b2&1)===1)throw A.b(B.bh)
b3=b1?b2/2|0:b2
a0=b7.b
a2=b1?1:2
a2=(a9-a7)*a2
if(a2<0||b3>a0.a.length-a2)A.d(B.b)
j+=6
if(j>=0)a0=j>a1
else a0=!0
if(a0)A.d(B.b)
b4=b8.getUint16(j,!0)
if((b4&1)!==0&&b4>>>1>=n.length)throw A.b(B.eH)
B.a.i(k,new A.hf(a7,a9,b3,b1,b4))}b5=B.a.bs(p,s,new A.jj(),o)
b6=B.a.gK(k).b
b8=!0
if(b5<=2147483647)if(b6>=s)b8=b6!==b5&&b6!==b5+1
if(b8)throw A.b(B.ay)},
a6(a){var t,s,r,q=this,p=q.z
p===$&&A.f()
if(a>=p)return B.cN
p=q.b
p===$&&A.f()
t=a*8
s=p.p(154+t)
r=q.b.p(158+t)
if(r>0){p=q.c
p===$&&A.f()
p.m(s,r)}return new A.v(s,r)},
gaa(){var t,s,r=this.ay
if(r!=null)return r
t=this.a
t===$&&A.f()
s=t.cM("Data")
if(s==null)throw A.b(B.hl)
return this.ay=new A.M(s,A.y(s))},
b2(a){var t,s,r,q,p=this.as,o=p.length
for(t=o,s=0;s<t;){r=B.c.D(s+t,2)
if(!(r<o))return A.a(p,r)
q=p[r]
if(a<q.a)t=r
else if(a>=q.b)s=r+1
else return q}throw A.b(B.dx)},
cQ(a){var t,s,r=this.b2(a),q=r.br(a)
if(!r.d){t=this.b
t===$&&A.f()
return t.n(q)}t=this.b
t===$&&A.f()
t.m(q,1)
t=t.a
if(!(q>=0&&q<t.length))return A.a(t,q)
s=t[q]
t=B.ab.h(0,s)
return t==null?s:t}}
A.jh.prototype={
$2(a,b){return A.A(a)+A.A(b)},
$S:2}
A.ji.prototype={
$1(a){return A.A(a)>4194304},
$S:0}
A.jj.prototype={
$2(a,b){return A.A(a)+A.A(b)},
$S:2}
A.km.prototype={
$1(a){return A.mG(a)!==B.a.gY(this.a)},
$S:20}
A.lr.prototype={
$2(a,b){var t=u.kE
return B.c.U(t.a(a).a,t.a(b).a)},
$S:48}
A.h6.prototype={}
A.kn.prototype={
$2(a,b){var t=u.k
return B.c.U(t.a(a).a,t.a(b).a)},
$S:14}
A.eH.prototype={}
A.h7.prototype={
cw(a){var t,s,r,q,p,o=this.b
if(o!=null)return o
o=this.a
t=o.length
for(s=t,r=0;r<s;){q=B.c.D(r+s,2)
if(!(q<t))return A.a(o,q)
p=o[q]
if(a<p.a)s=q
else if(a>=p.b)r=q+1
else return p}throw A.b(B.is)}}
A.d3.prototype={}
A.bz.prototype={}
A.kp.prototype={
$2(a,b){return A.ok(this.a,a,b)},
$1(a){return this.$2(a,null)},
$S:49}
A.ko.prototype={
$1(a){return u.he.a(a).b.b===40},
$S:50}
A.lo.prototype={
$3(a,b,c){if(a<b||a>c)throw A.b(B.e5)
return a},
$S:19}
A.lG.prototype={
$1(a){return!this.a.v(A.A(a))},
$S:0}
A.lH.prototype={
$1(a){return A.A(a)>=this.a},
$S:0}
A.lI.prototype={
$1(a){return A.A(a)>=this.a},
$S:0}
A.bU.prototype={}
A.kq.prototype={
$0(){return this.a+1},
$S:8}
A.kr.prototype={
$1(a){return u.ih.a(a).a},
$S:105}
A.ks.prototype={
gbn(){var t=this.b.b
t===$&&A.f()
return(t.n(10)&512)!==0?"1Table":"0Table"},
ec(a2){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a=this,a0=u.gh,a1=A.a6(a0.a(a2),u.n9)
B.a.ac(a1,new A.kC())
a0.a(a1)
a.go!==$&&A.aK()
a.go=a1
for(a0=a1.length,t=a.b,s=t.f,r=0,q=0;q<a0;++q){p=a1[q]
o=p.a
n=!0
if(o>=r){m=p.b
if(m>=o){s===$&&A.f()
o=m>s}else o=n}else o=n
if(o)throw A.b(B.eU)
r=p.b}a.fJ()
for(a0=a1.length,l=0,q=0;q<a1.length;a1.length===a0||(0,A.w)(a1),++q){p=a1[q]
if(!p.d)continue
for(k=p.a,s=p.b,o=p.c,n=o!=null,m=p.f,j=p.w,i=p.r;k<s;++k){++l
if(l>8388608)throw A.b(B.iD)
h=t.cQ(k)
if(h===1&&n)if(i){g=t.gaa()
f=!(o<0)
if(f)e=o>g.a.length-4
else e=!0
if(e)A.d(B.b)
e=g.b
d=e.getInt32(o,!0)
if(d>=68){c=o+4
if(c>=0)b=c>g.a.length-2
else b=!0
if(b)A.d(B.b)
e=e.getUint16(c,!0)!==68}else e=!0
if(e)A.d(B.dP)
if(!f||d<0||o>g.a.length-d)A.d(B.b)
a.aU(B.bu,A.B(g.a,o,o+d),new A.bn("Data",o,d,"NilPICFAndBinData"))}else a.fP(k,o,j)
else if(h===20&&m&&n)a.fN(k,o,j)}}a.fS()
a.fQ()
a.fF()
a0=A.D(a.c,u.ix)
a1=A.D(a.d,u.iH)
t=A.D(a.e,u.ic)
s=A.D(a.f,u.jS)
A.D(a.r,u.oI)
A.D(a.w,u.ks)
A.D(a.x,u.lD)
return new A.fy(a0,a1,t,s)},
h0(a){var t,s,r,q,p,o=this.go
o===$&&A.f()
t=o.length
for(s=t,r=0;r<s;){q=B.c.D(r+s,2)
if(!(q<t))return A.a(o,q)
if(o[q].b<=a)r=q+1
else s=q}if(r!==t){if(!(r>=0&&r<t))return A.a(o,r)
p=o[r].a>a}else p=!0
if(p)return null
if(!(r>=0&&r<t))return A.a(o,r)
return o[r]},
a7(){if(++this.fr>4096)throw A.b(B.z)},
bl(a){if(a<0||a>67108864-this.dy)throw A.b(B.bk)
this.dy+=a},
aU(a,b,c){var t,s,r=this,q=a.b+":"+c.a+":"+c.b+":"+c.c+":"+c.d,p=r.y,o=p.h(0,q)
if(o!=null)return o
r.a7()
r.bl(b.length)
t=r.w
s="artifact-"+(t.length+1)
B.f.a0(new Uint8Array(A.a0(b)))
B.a.i(t,new A.bG(s,a))
p.j(0,q,s)
return s},
fJ(){var t,s=this,r=s.e,q=r.length,p=s.c,o=p.length
try{s.fO()
s.dL(!1)
s.dL(!0)}catch(t){if(A.a4(t) instanceof A.c){B.a.aL(r,q,r.length)
B.a.aL(p,o,p.length)
s.ax.W(0)
B.a.W(s.ay)
s.ch.W(0)
s.fy=null
s.gbn()
s.a7()
B.a.i(s.x,new A.a8())}else throw t}},
dN(a,b,c,d,e,f){var t,s,r,q,p,o,n,m
if(++this.fx>5e4||f>32)throw A.b(B.ip)
if(c>a.a.length||b>c-8)throw A.b(B.dQ)
t=a.n(b)
s=a.p(b+4)
if(s>c-b-8)throw A.b(B.jZ)
r=b+8
q=r+s
p=A.h([],u.pc)
o=t&15
if(o===15)for(n=f+1;r<q;){m=this.dN(a,r,q,d,e,n)
B.a.i(p,m)
r=m.c}return new A.bR(a,b,q,o,t>>>4,a.n(b+2),e,d,p)},
b7(a,b,c,d,e){return this.dN(a,b,c,d,e,0)},
dK(a7){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6=a7.f
if(a6!==61451&&a6!==61729&&a6!==61730)return A.jQ()
t=a7.e
s=t*6
r=a7.gaa()
r.m(0,s)
q=A.jQ()
p=A.z(u.S)
for(a6=q.a,o=r.b,n=r.a,m=n.length,l=m-2,k=m-4,j=q.c,i=q.b,h=m-6,g=this.x,f=s,e=0;e<t;++e){d=e*6
c=d>l
if(c)A.d(B.b)
b=o.getUint16(d,!0)
d+=2
c=d>k
if(c)A.d(B.b)
a=o.getUint32(d,!0)
a0=b&16383
if(!p.i(0,a0))throw A.b(B.ha)
if(a0>=900&&a0<=903&&(b&16384)!==0)throw A.b(B.jF)
if(a0===461&&(b&16384)!==0)throw A.b(B.k6)
if((b&32768)!==0){if(a0===325&&a!==0){d=f>=0
if(d)c=f>h
else c=!0
if(c)A.d(B.b)
if(d)d=f>l
else d=!0
if(d)A.d(B.b)
a1=o.getUint16(f,!0)
d=f+4
if(d>=0)c=d>l
else c=!0
if(c)A.d(B.b)
a2=o.getUint16(d,!0)
d=a2===65520
a3=d?4:a2
if((a2===8||d)&&a1*a3===a){a4=a+6
if(++this.fr>4096)A.d(B.z)
B.a.i(g,new A.a8())}else a4=a}else a4=a
if(f>=0)d=f>m-a4
else d=!0
if(d)A.d(B.b)
a5=f+a4
i.j(0,a0,A.B(n,f,a5))
f=a5}else{a6.j(0,a0,a)
if((b&16384)!==0)j.i(0,a0)}}if(f!==m)throw A.b(B.dU)
return q},
dV(a4,a5,a6){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2=this,a3=null
u.lH.a(a6)
if(a4.f!==61444||a4.d!==15)throw A.b(B.ic)
t=A.jQ()
t.C(0,a2.CW)
for(s=a4.x,r=s.length,q=a3,p=q,o=0,n=0,m=0;m<s.length;s.length===r||(0,A.w)(s),++m){l=s[m]
k=l.f
if(k===61450){if(p==null){k=l.a
j=l.b
i=j+8
j=l.c-j-8
if(j<0||i>k.a.length-j)A.d(B.b)
k=A.B(k.a,i,i+j)
A.y(k)
k=k.length!==8||l.d!==2}else k=!0
if(k)throw A.b(B.ek)
k=l.a
j=l.b
i=j+8
j=l.c-j-8
if(j<0||i>k.a.length-j)A.d(B.b)
k=k.a
h=i+j
g=A.B(k,i,h)
f=A.y(g)
g=0>g.length-4
if(g)A.d(B.b)
p=f.getUint32(0,!0)
if(j<0||i>k.length-j)A.d(B.b)
k=A.B(k,i,h)
j=A.y(k)
k=4>k.length-4
if(k)A.d(B.b)
o=j.getUint32(4,!0)
n=l.e}else if(k===61451||k===61729||k===61730)t.C(0,a2.dK(l))
else if(k===61453){k=l.a
j=l.b
i=j+8
j=l.c-j-8
if(j<0||i>k.a.length-j)A.d(B.b)
k=k.a
h=i+j
g=A.B(k,i,h)
A.y(g)
if(g.length!==4||q!=null)throw A.b(B.ij)
if(j<0||i>k.length-j)A.d(B.b)
k=A.B(k,i,h)
j=A.y(k)
k=0>k.length-4
if(k)A.d(B.b)
q=j.getUint32(0,!0)}}if(p==null)throw A.b(B.hD)
s=t.a
e=s.h(0,128)
if(q!=null&&e!=null&&q!==e)throw A.b(B.jP)
d=s.h(0,390)
if(d==null)d=0
c=s.h(0,447)
if(c==null)c=0
if((a6==null?a3:a6.q(0,p))===!0&&(c&1048592)!==1048576&&B.cO.q(0,s.h(0,384))&&t.c.q(0,390)&&d!==0){b=a2.cd(d)
a=b!=null?B.a.cF(a2.c,new A.kA(b)):a3}else a=a3
a0=new A.jR(t,n,o,a,A.z(u.S))
r=a0.gdr()
r=r==null?a3:r.length
a2.bl(r==null?0:r)
a1=a0.hD()
r=a2.cx+a0.f
a2.cx=r
k=a2.cy
j=a1.r
i=j==null
h=i?a3:j.c.length
if(h==null)h=0
j=i?a3:j.d.length
k+=h+(j==null?0:j)
a2.cy=k
if(r>1e5||k>1e5)throw A.b(B.ia)
r=!0
if((o&8)===0)if(a1.ay.length===0)r=i&&n!==75&&(o&1)===0
if(r){a4.bR("OfficeArtSpContainer")
a2.a7()
B.a.i(a2.x,new A.a8())}return new A.h2(p,s,q,a5,o,a1)},
h3(a,b){return this.dV(a,b,null)},
fO(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2=this,a3=a2.b,a4=a3.a6(50),a5=a4.a,a6=a4.b
if(a6===0)return
t=a3.c
t===$&&A.f()
s=t.N(0,a5,a6)
r=new A.M(s,A.y(s))
q=a2.b7(r,0,a6,a2.gbn(),a5)
if(q.f!==61440||q.d!==15)throw A.b(B.eY)
p=a2.aU(B.V,s,new A.bn(a2.gbn(),a5,a6,"OfficeArtContent"))
a2.fy=p
for(t=q.x,o=t.length,n=a2.CW,m=a2.ay,l=a2.x,k=!1,j=0;j<t.length;t.length===o||(0,A.w)(t),++j){i=t[j]
if(i.f===61441){h=i.x
g=h.length
f=i.e
e=g!==f
d=e&&i.d===15&&f===1&&g>=2&&g<=4095&&B.a.ae(h,new A.ku())
g=!0
if(!k)if(i.d===15)g=e&&!d
if(g)throw A.b(B.jl)
B.a.C(m,h)
if(d){for(c=1;c<=m.length;++c)a2.cd(c)
if(++a2.fr>4096)A.d(B.z)
B.a.i(l,new A.a8())}k=!0}else n.C(0,a2.dK(i))}b=q.c
a=A.z(u.S)
for(t=s.length,o=t-1;b<a6;){if(b>=0)n=b>o
else n=!0
if(n)A.d(B.b)
if(!(b>=0&&b<t))return A.a(s,b)
a0=s[b]
if(a0>1||!a.i(0,a0))throw A.b(B.h7)
n=a3.b
n===$&&A.f()
m=10>n.a.length-2
if(m)A.d(B.b)
n=(n.b.getUint16(10,!0)&512)!==0?"1Table":"0Table"
a1=a2.b7(r,b+1,a6,n,a5)
if(a1.f!==61442||a1.d!==15)throw A.b(B.h6)
new A.kv(a2,p,a2.eR(a0===1),a0).$1(a1)
b=a1.c}},
e1(a){return a>=34&&B.c.L(a-4,30)===0},
eR(a){var t,s,r,q,p,o,n=this.b,m=n.a6(a?41:40),l=m.a,k=m.b
if(k===0)return B.cP
if(!this.e1(k))return B.cP
t=B.c.D(k-4,30)
if(t>4096)throw A.b(B.bl)
n=n.c
n===$&&A.f()
n.m(l,k)
s=l+(t+1)*4
r=A.z(u.S)
for(q=0;q<t;++q){p=s+q*26
if(p>=0)o=p>n.a.length-4
else o=!0
if(o)A.d(B.b)
r.i(0,n.b.getUint32(p,!0))}return r},
dL(c3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7=this,b8=null,b9=b7.b,c0=b9.a6(c3?41:40),c1=c0.a,c2=c0.b
if(c2===0)return
if(!b7.e1(c2)){b7.gbn()
b7.a7()
B.a.i(b7.x,new A.a8())
return}t=B.c.D(c2-4,30)
if(t>4096)throw A.b(B.bl)
s=b9.c
s===$&&A.f()
r=s.N(0,c1,c2)
s=A.y(r)
q=b7.gbn()
b7.aU(B.V,r,new A.bn(q,c1,c2,c3?"PlcfSpaHdr":"PlcfSpaMom"))
if(c3){q=b9.Q
q===$&&A.f()
if(1>=q.length)return A.a(q,1)
p=q[1]}else{q=b9.e
q===$&&A.f()
p=q}if(c3){q=b9.e
q===$&&A.f()
o=b9.Q
o===$&&A.f()
if(0>=o.length)return A.a(o,0)
n=q+o[0]}else n=0
m=(t+1)*4
for(q=b7.e,o=b7.ax,l=r.length,k=l-4,l-=2,j=b7.x,i=-1,h=0;h<t;++h,i=e){if(++b7.fr>4096)A.d(B.z)
g=h*4
f=g>k
if(f)A.d(B.b)
e=s.getUint32(g,!0)
g=n+e
d=b7.h0(g)
f=!0
if(e>i)if(e<p)f=(d==null?b8:d.d)!==!0||b9.cQ(g)!==8
if(f)throw A.b(B.hS)
c=m+h*26
if(c>=0)f=c>k
else f=!0
if(f)A.d(B.b)
b=s.getUint32(c,!0)
f=c+20
if(f>=0)a=f>l
else a=!0
if(a)A.d(B.b)
a0=s.getUint16(f,!0)
a1=a0>>>5&15
f=!0
if((a0>>>1&3)<=2)if((a0>>>3&3)<=2)if(a1<=5)f=a1!==1&&a1!==3&&(a0>>>9&15)>3||(a0&8192)!==0
if(f)throw A.b(B.fc)
f=b9.b
f===$&&A.f()
a=10>f.a.length-2
if(a)A.d(B.b)
f.b.getUint16(10,!0)
a2=o.h(0,new A.v(c3,b))
f=a2==null
if(f){if(++b7.fr>4096)A.d(B.z)
B.a.i(j,new A.a8())}a3=f?b8:a2.b.h(0,260)
a=c+4
if(a>=0)a4=a>k
else a4=!0
if(a4)A.d(B.b)
a=s.getInt32(a,!0)
a4=c+8
if(a4>=0)a5=a4>k
else a5=!0
if(a5)A.d(B.b)
a4=s.getInt32(a4,!0)
a5=c+12
if(a5>=0)a6=a5>k
else a6=!0
if(a6)A.d(B.b)
a5=s.getInt32(a5,!0)
a6=c+16
if(a6>=0)a7=a6>k
else a7=!0
if(a7)A.d(B.b)
a6=s.getInt32(a6,!0)
a7=f?b8:a2.d
a8=a3==null||a3===0?b8:b7.cd(a3)
a9=f?b8:a2.c
if(a9==null)a9=f?b8:a2.b.h(0,128)
b0=f?b8:a2.b.h(0,138)
b1=d.w
b2=f?b8:(a2.e&8)!==0
b3=f?b8:a2.f
b4=f?b8:a2.b.h(0,256)
if(b4==null)b4=0
b5=f?b8:a2.b.h(0,257)
if(b5==null)b5=0
b6=f?b8:a2.b.h(0,258)
if(b6==null)b6=0
f=f?b8:a2.b.h(0,259)
if(f==null)f=0
B.a.i(q,new A.ee(b,g,c3,a,a4,a5,a6,a7,a8,a9,b0,b1,b2===!0,(b4&2147483647)-((b4&2147483648)>>>0),(b5&2147483647)-((b5&2147483648)>>>0),(b6&2147483647)-((b6&2147483648)>>>0),(f&2147483647)-((f&2147483648)>>>0),b3))}if(new A.M(r,s).p(t*4)<=i)throw A.b(B.ed)},
cd(a){var t,s,r,q=this
if(a<1||a>q.ay.length)throw A.b(B.j7)
t=q.ch
if(t.v(a))return t.h(0,a)
s=q.ay
r=a-1
if(!(r>=0&&r<s.length))return A.a(s,r)
r=s[r]
s=q.fy
s.toString
s=q.dj(r,s)
t.j(0,a,s)
return s},
fP(b1,b2,b3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8=this,a9=null,b0="Data"
a8.a7()
t=a8.z
s=t.h(0,b2)
if(s==null){r=a8.b.gaa()
if(b2<0||b2+6>r.a.length){a8.a7()
B.a.i(a8.x,new A.a8())
return}q=r.B(b2)
if(q<68||b2+q>r.a.length||r.n(b2+4)!==68){a8.a7()
B.a.i(a8.x,new A.a8())
return}p=r.N(0,b2,q)
o=new A.M(p,A.y(p))
n=o.n(6)
m=n===94
l=new A.bn(b0,b2,q,m?"PICFLinkedFileName":"PICFAndOfficeArtData")
k=a8.aU(m?B.bu:B.V,p,l)
j=o.F(28)
i=o.F(30)
if(j<=0||i<=0){a8.a7()
B.a.i(a8.x,new A.a8())
return}h=j*o.n(32)
g=i*o.n(34)
if(h<15e3||h>3168e4||g<15e3||g>3168e4){a8.a7()
B.a.i(a8.x,new A.a8())
return}f=B.c.D(h,1000)
e=B.c.D(g,1000)
if(m){o.m(68,1)
d=p.length
if(68>=d)return A.a(p,68)
c=p[68]
if(c===0||69+c!==d)throw A.b(B.bq)
b=o.N(0,69,c)
if(B.f.J(b,new A.kw()))throw A.b(B.bq)
a=A.ai(b,0,a9)
a8.a7()
d=a8.x
B.a.i(d,new A.a8())
a8.a7()
B.a.i(d,new A.a8())
s=new A.eR(l,k,a9,f,e,B.aS,a,!1,a9)}else{if(n!==100&&n!==102)throw A.b(B.jW)
if(n===102){o.m(68,1)
if(68>=p.length)return A.a(p,68)
c=p[68]
a=A.ai(o.N(0,69,c),0,a9)
a0=69+c
a8.a7()
B.a.i(a8.x,new A.a8())}else{a=a9
a0=68}d=p.length
a1=a8.b7(o,a0,d,b0,b2)
a2=a8.h3(a1,k)
a0=a1.c
a3=A.h([],u.pc)
while(a0<d){a4=a8.b7(o,a0,d,b0,b2)
a5=a4.f
if(a5!==61447)a5=a5<61464||a5>61719
else a5=!1
if(a5)throw A.b(B.hO)
B.a.i(a3,a4)
a0=a4.c}a6=a3.length===1&&a2.b.v(260)?a8.dj(B.a.gbX(a3),k):a9
if(a6==null){a8.a7()
B.a.i(a8.x,new A.a8())}s=new A.eR(l,k,a6,f,e,a2.b,a,(a2.e&8)!==0,a2.f)}t.j(0,b2,s)}t=s.f
d=t.h(0,256)
d=B.c.af(d==null?0:d,32)
a5=t.h(0,257)
a5=B.c.af(a5==null?0:a5,32)
a7=t.h(0,258)
a7=B.c.af(a7==null?0:a7,32)
t=t.h(0,259)
B.a.i(a8.d,new A.ej(b1,s.c,s.d,s.e,d,a5,a7,B.c.af(t==null?0:t,32),b3,s.w))},
dj(a,b){var t,s,r,q,p,o,n,m,l,k,j=this
if(a.f!==61447)return j.bZ(a,b)
t=a.gaa()
t.m(0,36)
if(a.d!==2)throw A.b(B.im)
t.m(33,1)
s=t.a
r=s.length
if(33>=r)return A.a(s,33)
q=s[33]
p=t.p(20)
if((q&1)===1||q>254)throw A.b(B.ib)
o=36+q
t.m(0,o)
if(o<r){n=j.b7(t,o,r,a.w,a.r+a.b+8)
s=n.c
if(s!==r||s-n.b!==p)throw A.b(B.f8)
return j.bZ(n,b)}if(t.p(24)===0)return null
m=t.p(28)
if(m===4294967295||p<8)throw A.b(B.dJ)
s=j.b
r=s.b
r===$&&A.f()
r.m(m,p)
l=m+p
k=j.b7(r,m,l,"WordDocument",0)
if(k.c!==l)throw A.b(B.dM)
return j.bZ(k,j.aU(B.V,s.b.N(0,m,p),k.bR("OfficeArtBlip")))},
bZ(b4,b5){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1=this,b2=null,b3="OfficeArtBlip"
b1.a7()
q=b4.f
A:{if(61466===q){p=B.v
break A}if(61467===q){p=B.w
break A}if(61468===q){p=B.lU
break A}if(61469===q||61482===q){p=B.G
break A}if(61470===q){p=B.B
break A}if(61471===q){p=B.I
break A}if(61481===q){p=B.H
break A}p=B.a_
break A}t=p
switch(t){case B.G:p=B.pq.q(0,b4.e)
break
case B.B:p=b4.e===1761
break
case B.H:p=b4.e===1765
break
case B.I:p=b4.e===1961
break
case B.v:p=b4.e===981
break
case B.w:p=b4.e===535
break
default:p=!1
break}s=p
o=t===B.G||t===B.B||t===B.H
switch(t){case B.G:p=B.pE.q(0,b4.e)
break
case B.B:p=B.pv.q(0,b4.e)
break
case B.H:p=B.pr.q(0,b4.e)
break
case B.I:p=B.po.q(0,b4.e)
break
case B.v:p=B.pG.q(0,b4.e)
break
case B.w:p=B.pe.q(0,b4.e)
break
default:p=!0
break}n=b2
if((t===B.v||t===B.w)&&b4.d===0&&p){r=null
try{p=b4.gaa().N(0,0,b4.gaa().a.length)
m=t
l=67108864-b1.dy
k=new A.cY(p,A.y(p))
j=s?32:16
k.m(j,34)
i=k.p(j)
h=k.B(j+4)
g=k.B(j+8)
f=k.B(j+12)
e=k.B(j+16)
d=k.B(j+20)
c=k.B(j+24)
b=k.p(j+28)
a=j+32
k.m(a,1)
a0=p.length
if(!(a<a0))return A.a(p,a)
a1=p[a]
a=j+33
k.m(a,1)
if(!(a<a0))return A.a(p,a)
a2=p[a]
a3=j+34
a=!0
if(i!==0)if(i<=16777216)if(i<=l)if(b===a0-a3)if(a2===254)a=a1!==0&&a1!==254
if(a)A.d(B.hr)
a4=A.B(p,a3,b2)
if(a1===254){if(b!==i)A.d(B.iB)
a5=a4}else a5=A.tr(a4,i)
r=new A.hW(a5,A.oQ(a5,!1,b2,m,c,B.c.bO(l-i,0,8388608),new A.bt(h,g,f,e),d),a3,b)}catch(a6){if(!(A.a4(a6) instanceof A.c))throw a6}if(r!=null){a7=r.a
n=r.b}else{p=b4.b
a7=b4.a.N(0,p,b4.c-p)
b4.bR(b3)
t=B.a_}}else{m=!1
if(t===B.I)if(b4.d===0)if(p){m=b4.gaa()
l=s?33:17
l=m.a.length>=l
m=l}if(m){a8=(s?32:16)+1
a7=b4.gaa().N(0,a8,b4.gaa().a.length-a8)}else if(o&&b4.d===0&&p){a8=(s?32:16)+1
a7=b4.gaa().N(0,a8,b4.gaa().a.length-a8)
p=!1
switch(t){case B.B:if(a7.length>=24){p=u.t
p=A.hm(a7,A.h([137,80,78,71,13,10,26,10],p))&&A.hm(A.B(a7,12,b2),A.h([73,72,68,82],p))}break
case B.G:p=a7.length>=4&&A.hm(a7,A.h([255,216,255],u.t))
break
case B.H:if(a7.length>=8){p=u.t
p=A.hm(a7,A.h([73,73,42,0],p))||A.hm(a7,A.h([77,77,0,42],p))}break
default:break}if(!p)t=B.a_}else{p=b4.b
a7=b4.a.N(0,p,b4.c-p)
b4.bR(b3)
if(o)t=B.a_}}if(n==null)p=b2
else{p=n.r
p=p==null?b2:p.length}if(p==null)p=0
b1.bl(a7.length+p)
p=b1.c
a9="image-"+(p.length+1)
b0=new A.cE(a9,t,B.f.a0(new Uint8Array(A.a0(a7))),n)
m=b0.gcI()
m=m==null?b2:m.length
b1.bl(m==null?0:m)
B.a.i(p,b0)
if(!b0.geb()){b1.a7()
B.a.i(b1.x,new A.a8())}return a9},
fK(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5=this
if(a5.dx)return
a5.dx=!0
t=a5.b
s=t.e
s===$&&A.f()
s=A.h([s],u.t)
r=t.Q
r===$&&A.f()
B.a.C(s,r)
for(r=a5.db,q=u.kN,p=0,o=0;o<s.length;++o){if(!(o<7))return A.a(B.cv,o)
n=t.a6(B.cv[o])
m=n.a
l=n.b
if(l>0){if(l<10||B.c.L(l-4,6)!==0)throw A.b(B.ik)
k=t.c
k===$&&A.f()
j=m>k.a.length-l
if(j)A.d(B.b)
k=A.B(k.a,m,m+l)
j=A.y(k)
i=B.c.D(l-4,6)
if(i>5e4)throw A.b(B.kd)
h=(i+1)*4
g=A.h([],q)
for(f=k.length,e=f-4,d=f-1,c=-1,b=0;b<i;++b,c=a1){a=b*4
a0=a>e
if(a0)A.d(B.b)
a1=j.getUint32(a,!0)
a=h+b*2
if(a>=0)a0=a>d
else a0=!0
if(a0)A.d(B.b)
if(!(a>=0&&a<f))return A.a(k,a)
a2=k[a]&31
if(a1>c){if(!(o<s.length))return A.a(s,o)
a0=a1>=s[o]||t.cQ(p+a1)!==a2}else a0=!0
if(a0)throw A.b(B.jf)
if(a2===19){if(g.length>=64)throw A.b(B.bm)
B.a.i(g,null)}else if(a2===20){if(g.length===0||B.a.gK(g)!=null)throw A.b(B.eG)
B.a.j(g,g.length-1,p+a1)}else if(a2===21){a0=g.length
if(a0===0)throw A.b(B.dA)
if(0>=a0)return A.a(g,-1)
a3=g.pop()
if(a3!=null){++a
a0=a>d
if(a0)A.d(B.b)
if(!(a<f))return A.a(k,a)
a4=k[a]
r.j(0,a3,(a4&34)===0&&(a4&128)!==0)}}else throw A.b(B.ev)}if(g.length!==0)throw A.b(B.hb)}if(!(o<s.length))return A.a(s,o)
p+=s[o]}},
fN(a,b,c){var t,s,r,q,p,o,n,m,l,k,j=this
j.fK()
t=j.db
if(t.h(0,a)===!1){j.b.b2(a).br(a)
j.a7()
B.a.i(j.x,new A.a8())
return}s=j.b.a
s===$&&A.f()
r=s.a
r===$&&A.f()
q=r.cA(r.gaF(),"ObjectPool")
r=B.c.af(b,32)
if(q!=null){p=q.c
p=!(p===B.m||p===B.k)}else p=!0
if(p)throw A.b(B.ft)
s=s.a
s===$&&A.f()
o=s.cA(q,"_"+r)
if(o!=null){s=o.c
s=!(s===B.m||s===B.k)}else s=!0
if(s)throw A.b(B.jb)
if(t.h(0,a)!==!0){j.a7()
B.a.i(j.x,new A.a8())}j.at.i(0,o.a)
for(t=j.bJ(o,"ObjectPool/"+o.b).c,s=t.length,n=0;n<s;++n){m=t[n]
if(m.a.toUpperCase()==="\x01OLE"&&m.b.length>=20){r=m.b
p=A.y(r)
l=4>r.length-4
if(l)A.d(B.b)
k=p.getUint32(4,!0)
l=16>r.length-4
if(l)A.d(B.b)
p.getUint32(16,!0)
l=0>r.length-4
if(l)A.d(B.b)
if(p.getUint32(0,!0)===33554433)if((k&4294963198)>>>0===0){r=12>r.length-4
if(r)A.d(B.b)
p.getUint32(12,!0)}}}j.a7()
B.a.i(j.f,new A.ef(a))},
fq(a,b){B.f.a0(new Uint8Array(A.a0(a.w)))
B.f.a0(new Uint8Array(A.a0(a.Q)))
B.f.a0(new Uint8Array(A.a0(a.as)))
return new A.dz()},
cs(a){return this.as.am(a.a,new A.kB(this,a))},
bJ(a,b){var t,s,r,q,p,o,n=this,m=n.Q,l=a.a,k=m.h(0,l)
if(k!=null)return k
n.a7()
t=A.h([n.fq(a,"")],u.bs)
s=A.h([],u.aH)
r=a.x
q=A.o8("Root Entry")
p=new A.hL(A.mb(a.w),r,A.e_(null,a.Q),A.e_(null,a.as),q)
A.nm(r)
new A.kt(n,t,p,s).$3(a,"",0)
o=p.hl()
n.bl(o.length)
r=B.f.a0(new Uint8Array(A.a0(o)))
q=A.D(s,u.mM)
A.D(t,u.iv)
q=new A.fw(r,q)
m.j(0,l,q)
return q},
fF(){var t,s,r,q,p,o,n,m,l,k,j,i=this,h=i.b.a
h===$&&A.f()
t=h.a
t===$&&A.f()
s=t.cA(t.gaF(),"ObjectPool")
if(s!=null){t=s.c
t=!(t===B.m||t===B.k)}else t=!0
if(t)return
h=h.a
h===$&&A.f()
h=h.cB(s)
t=h.length
r=i.x
q=i.at
p=0
for(;p<t;++p){o=h[p]
if(q.q(0,o.a))continue
n="ObjectPool/"+o.b
m=o.c
l=m!==B.m
k=!l||m===B.k?"ReconstructedCompoundStorage":"CompoundStream"
j=!l||m===B.k?i.bJ(o,n).b:i.cs(o)
i.aU(B.kp,j,new A.bn(n,0,0,k))
if(++i.fr>4096)A.d(B.z)
B.a.i(r,new A.a8())}},
fQ(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a=this
for(t=["Macros","_VBA_PROJECT_CUR","VBA"],s=t.length,r=u.N,q=a.r,p=a.w,o=A.N(p),n=o.k("o(1)"),m=o.k("a3<1>"),l=o.k("p(1)"),o=o.k("bK<1,p>"),k=o.k("l.E"),j=u.X,i=a.b,h=a.x,g=0;g<s;++g){f=t[g]
e=i.a
e===$&&A.f()
e=e.a
e===$&&A.f()
d=e.gaF()
e.bp(d)
d=e.y.h(0,d.a)
c=d==null?null:d.h(0,A.dU(f))
if(c!=null){e=c.c
e=!(e===B.m||e===B.k)}else e=!0
if(e)continue
e=a.bJ(c,c.b).c
d=A.N(e)
if(!new A.X(e,d.k("p(1)").a(new A.kx()),d.k("X<1,p>")).aM(0).hn(A.mk(["PROJECT","VBA/DIR","VBA/_VBA_PROJECT"],j))){if(++a.fr>4096)A.d(B.z)
B.a.i(h,new A.a8())}e=A.a6(new A.bK(new A.a3(p,n.a(new A.ky()),m),l.a(new A.kz()),o),k)
b=A.ae(e,!1,r)
b.$flags=3
B.a.i(q,new A.em())}},
fS(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6=this
for(t=["_signatures","_xmlsignatures"],s=t.length,r=a6.b,q=0;q<s;++q){p=t[q]
o=r.a
o===$&&A.f()
o=o.a
o===$&&A.f()
n=o.gaF()
o.bp(n)
n=o.y.h(0,n.a)
m=n==null?null:n.h(0,A.dU(p))
if(m==null)continue
o=m.c
n=o!==B.m
l=!n||o===B.k?a6.bJ(m,m.b).b:a6.cs(m)
k=m.b
j=!n||o===B.k?0:l.length
a6.aU(B.ko,l,new A.bn(k,0,j,!n||o===B.k?"ReconstructedSignatureStorage":"DocumentSignatureStream"))}i=r.a6(60)
h=i.a
g=i.b
if(g===0)return
t=r.c
t===$&&A.f()
t=t.N(0,h,g)
s=A.y(t)
f=new A.M(t,s)
if(f.n(0)!==65535||f.n(4)!==4)throw A.b(B.fZ)
e=f.n(2)
if(e>4096)throw A.b(B.hJ)
d=A.h([],u.s)
c=A.z(u.N)
for(o=t.length,n=o-2,k=u.t,b=6,a=0;a<e;++a){if(b>=0)j=b>n
else j=!0
if(j)A.d(B.b)
a0=s.getUint16(b,!0)
b+=2
if(a0>4096)throw A.b(B.hX)
j=a0*2+4
if(b>=0)a1=b>o-j
else a1=!0
if(a1)A.d(B.b)
a1=A.h([],k)
for(a2=0;a2<a0;++a2){a3=b+a2*2
if(a3>=0)a4=a3>n
else a4=!0
if(a4)A.d(B.b)
a1.push(s.getUint16(a3,!0))}A.dc(a1)
p=A.ai(a1,0,null)
if(!c.i(0,p))throw A.b(B.hV)
B.a.i(d,p)
b+=j}for(k=d.length,q=0;q<d.length;d.length===k||(0,A.w)(d),++q){p=d[q]
j=b>=0
if(j)a1=b>n
else a1=!0
if(a1)A.d(B.b)
a5=2+s.getUint16(b,!0)*2
if(j)a1=b>o-a5
else a1=!0
if(a1)A.d(B.b)
if(B.pd.q(0,p)){if(j)j=b>o-a5
else j=!0
if(j)A.d(B.b)
j=A.B(t,b,b+a5)
a1=r.b
a1===$&&A.f()
a3=10>a1.a.length-2
if(a3)A.d(B.b)
a1=(a1.b.getUint16(10,!0)&512)!==0?"1Table":"0Table"
a6.aU(B.bv,j,new A.bn(a1,h+b,a5,"StwUser/"+p+"/WordSigBlob"))}b+=a5}if(b!==o)throw A.b(B.jJ)}}
A.kC.prototype={
$2(a,b){var t=u.n9
return B.c.U(t.a(a).a,t.a(b).a)},
$S:53}
A.kA.prototype={
$1(a){return u.ix.a(a).a===this.a},
$S:54}
A.ku.prototype={
$1(a){var t,s
u.mb.a(a)
t=!1
if(a.f===61447)if(a.d===2)if(a.gaa().a.length===36){s=a.gaa()
s.m(33,1)
s=s.a
if(33>=s.length)return A.a(s,33)
if(s[33]===0)if(a.gaa().p(24)>0)if(a.gaa().p(28)!==4294967295){t=a.e
s=a.gaa()
s.m(0,1)
s=s.a
if(0>=s.length)return A.a(s,0)
if(t!==s[0]){s=a.gaa()
s.m(1,1)
s=s.a
if(1>=s.length)return A.a(s,1)
s=t===s[1]
t=s}else t=!0}}return t},
$S:55}
A.kv.prototype={
$1(a){var t,s,r,q,p,o=this
if(a.f===61444){t=o.a
s=t.dV(a,o.b,o.c)
t=t.ax
r=o.d===1
q=s.a
if(t.v(new A.v(r,q)))throw A.b(B.jk)
t.j(0,new A.v(r,q),s)}else for(t=a.x,r=t.length,p=0;p<t.length;t.length===r||(0,A.w)(t),++p)o.$1(t[p])},
$S:56}
A.kw.prototype={
$1(a){return a<32},
$S:0}
A.kB.prototype={
$0(){var t=this.a.b.a
t===$&&A.f()
return t.cL(this.b)},
$S:57}
A.kt.prototype={
$3(a0,a1,a2){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a=this
if(a2>32)throw A.b(B.ei)
t=a.a
s=t.b.a
s===$&&A.f()
s=s.a
s===$&&A.f()
s=s.cB(a0)
r=s.length
q=a.d
p=a.c
o=a1+"/"
n=a1.length===0
m=a2+1
l=a.b
k=0
for(;k<r;++k){j=s[k]
if(++t.fr>4096)A.d(B.z)
i=j.b
if(B.e.q(i,"/")||B.e.q(i,"\\")||i==="."||i==="..")throw A.b(B.iT)
i=n?i:o+i
h=j.w
g=j.Q
f=j.as
B.f.a0(new Uint8Array(A.a0(h)))
B.f.a0(new Uint8Array(A.a0(g)))
B.f.a0(new Uint8Array(A.a0(f)))
e=j.c
if(e===B.m||e===B.k){B.a.i(l,new A.dz())
e=j.x
d=p.dg(i)
if(e>4294967295)A.d(A.cq(e,"stateBits",null))
d.e=A.mb(h)
d.f=e
d.r=A.e_(null,g)
d.w=A.e_(null,f)
a.$3(j,i,m)}else{c=t.cs(j)
e=c.length
b=t.dy
if(e>67108864-b)A.d(B.bk)
t.dy=b+e
B.a.i(q,new A.cI(i,B.f.a0(new Uint8Array(A.a0(c)))))
p.hj(i,c,h,g,f,j.x)}}},
$S:58}
A.kx.prototype={
$1(a){return u.mM.a(a).a.toUpperCase()},
$S:59}
A.ky.prototype={
$1(a){return u.ks.a(a).b===B.bv},
$S:60}
A.kz.prototype={
$1(a){return u.ks.a(a).a},
$S:61}
A.bR.prototype={
gaa(){var t=this.b
t=this.a.N(0,t+8,this.c-t-8)
return new A.M(t,A.y(t))},
bR(a){var t=this,s=t.b
return new A.bn(t.w,t.r+s,t.c-s,a)}}
A.h2.prototype={}
A.eR.prototype={}
A.jP.prototype={
C(a,b){var t,s,r,q,p,o,n,m,l,k
for(t=b.a,t=new A.a9(t,A.u(t).k("a9<1,2>")).gE(0),s=this.c,r=b.c,q=this.a,p=this.b;t.t();){o=t.d
n=o.a
m=q.h(0,n)
l=o.b
if(m!=null&&B.ps.q(0,n)){k=B.c.D(l,65536)
l=((k|B.c.D(m,65536))&65535)*65536+((m&65535&~k|l&k)>>>0)}q.j(0,n,l)
p.Z(0,n)
if(r.q(0,n))s.i(0,n)
else s.Z(0,n)}for(t=b.b,t=new A.a9(t,A.u(t).k("a9<1,2>")).gE(0);t.t();){o=t.d
r=o.a
p.j(0,r,o.b)
q.Z(0,r)
s.Z(0,r)}}}
A.jR.prototype={
gdr(){var t,s=this,r=s.r
if(r===$){t=s.fL()
s.r!==$&&A.mY()
s.r=t
r=t}return r},
fL(){var t,s,r,q,p=this.a,o=p.b
if(o.v(1855))throw A.b(B.j_)
p=p.a.h(0,1792)
if((p==null?0:p)!==0)throw A.b(B.fW)
t=o.h(0,1792)
if(t==null)return null
p=t.length
if(p<20||p>16777236)throw A.b(B.je)
for(s=0;s<16;++s){if(!(s<p))return A.a(t,s)
if(t[s]!==B.o3[s])throw A.b(B.ej)}r=new A.M(t,A.y(t))
q=r.p(16)
if(q!==p-20)throw A.b(B.fI)
return r.N(0,20,q)},
hD(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1=this,a2=null,a3=1855,a4=a1.gdr()
if(a4==null){t=a1.a.a
t=t.v(a3)||t.v(1792)}else t=!0
if(t){a1.a9(a3,3)
a1.a9(a3,2)
a1.a9(a3,1)
a1.a9(a3,0)
A.td(a4)}t=a1.a
s=t.a
r=A.u(s).k("I<1>")
if(new A.I(s,r).J(0,new A.jU())){a1.a9(447,4)
q=a1.aD(384,9)
a1.bF(385)
a1.bH(386)
p=s.h(0,384)
if((p==null?0:p)!==0)a1.bF(387)
a1.bH(388)
a1.dW(395,-23592960,23592960)
a1.dW(396,-100,100)
a1.a9(447,5)
a1.fe()
s.h(0,392)
a1.a9(447,6)
o=new A.ix(q)}else o=a2
if(new A.I(s,r).J(0,new A.jV())){q=a1.a9(511,3)
p=a1.aD(452,4)
a1.bF(448)
a1.bH(449)
a1.dD(459,20116800)
n=a1.aD(461,4)
a1.aD(462,10)
a1.aD(470,2)
a1.aD(471,2)
m=new A.iy(q,p,n)}else m=a2
if(new A.I(s,r).J(0,new A.jW())){a1.a9(575,1)
q=a1.aD(512,5)
a1.bF(513)
a1.bH(516)
p=s.h(0,517)
if(p!=null)B.c.af(p,32)
p=s.h(0,518)
if(p!=null)B.c.af(p,32)
a1.a9(575,0)
l=new A.iz(q)}else l=a2
if(new A.I(s,r).J(0,new A.jX())){q=s.h(0,129)
if(q!=null)B.c.af(q,32)
q=s.h(0,130)
if(q!=null)B.c.af(q,32)
q=s.h(0,131)
if(q!=null)B.c.af(q,32)
q=s.h(0,132)
if(q!=null)B.c.af(q,32)
a1.aD(133,4)
a1.aD(135,9)
a1.aD(136,5)
a1.aD(137,3)
a1.a9(191,1)
a1.a9(191,3)}if(B.af.J(0,new A.jY(a1))){s.h(0,911)
s.h(0,912)
s.h(0,913)
s.h(0,914)}for(q=B.af.gE(B.af),t=t.b,p=a1.e;q.t();){n=q.gA()
k=n===911||n===913?5:3
if(!t.v(n)){j=s.h(0,n)
j=(j==null?0:j)>k}else j=!0
if(j)p.i(0,n)}if(B.ae.J(0,new A.jZ(a1))){a1.bG(900)
a1.bG(901)
a1.bG(902)
a1.bG(903)}for(q=B.ae.gE(B.ae);q.t();){n=q.gA()
if(t.v(n))p.i(0,n)}i=a1.fh()
q=o==null
h=B.cO.q(0,q?a2:o.b)
n=a1.d
j=n==null
if((j?a2:n.geb())===!0)if((q?a2:o.b)===1){n=(j?a2:n.gcI())!=null
g=n}else g=!0
else g=!1
if(!B.p7.q(0,q?a2:o.b))n=!(h&&g)
else n=!1
if(n)p.i(0,384)
if(h&&!g)p.i(0,390)
if(!t.v(392)){n=s.h(0,392)
n=(n==null?0:n)!==0}else n=!0
if(n)p.i(0,392)
for(n=[384,385,386,388,395,396,447],j=n.length,f=0;f<j;++f){e=n[f]
if(t.v(e))p.i(0,e)}n=m==null
if((n?a2:m.b)!=null&&m.b!==0)p.i(0,452)
if(t.v(459))p.i(0,459)
if(!t.v(461)){j=n?a2:m.f
j=(j==null?0:j)!==0}else j=!0
if(j)p.i(0,461)
if(t.v(511))p.i(0,511)
if((l==null?a2:l.b)!=null&&l.b!==0)p.i(0,512)
if(!t.v(387))j=s.v(387)&&t.v(384)
else j=!0
if(j)p.i(0,387)
if(!t.v(450))if(s.v(450)){j=s.h(0,452)
j=(j==null?0:j)!==0||t.v(452)||t.v(511)||a1.a9(511,9)===!0}else j=!1
else j=!0
if(j)p.i(0,450)
if(!t.v(959)){j=s.h(0,959)
j=(B.c.D(j==null?0:j,65536)&32767)!==0}else j=!0
if(j)p.i(0,959)
for(j=u.S,r=A.bI(new A.I(s,r),j),r.C(0,new A.I(t,A.u(t).k("I<1>"))),r=A.eM(r,r.r,A.u(r).c),d=r.$ti.c;r.t();){c=r.d
if(c==null)c=d.a(c)
if(!(c<=63&&c!==4))b=c===4&&t.v(c)
else b=!0
if(b)p.i(0,c)
b=t.h(0,c)
a=!1
if((b==null?a2:b.length===0)===!0){if(c===390){b=s.h(0,384)
b=B.p8.q(0,b==null?0:b)}else b=!1
if(!b){if(c===453){b=s.h(0,452)
b=(b==null?0:b)===0&&!t.v(452)}else b=a
a=b}else a=!0}b=!1
if(c>=320)if(c<=767)if(!B.pt.q(0,c))if(!a)b=!(c===390&&h&&g)
if(b)p.i(0,c)
if(!(c>=192&&c<=255))b=c>=768&&c<=2047&&c!==896&&c!==897&&c!==959&&!B.ae.q(0,c)&&!B.af.q(0,c)
else b=!0
if(b)p.i(0,c)}r=!0
if(a1.a9(447,1)!==!0){if(a1.a9(447,2)===!1){q=q?a2:o.b
q=(q==null?0:q)!==0}else q=!1
if(!q)if(a1.a9(447,6)===!0)if(!t.v(269))if(!t.v(389)){t=s.h(0,269)
if((t==null?536870912:t)===536870912){t=s.h(0,389)
t=(t==null?536870912:t)!==536870912}else t=r}else t=r
else t=r
else t=!1
else t=r}else t=r
if(t)p.i(0,447)
if(a1.a9(511,0)===!0)t=(n?a2:m.a)===!1
else t=!1
if(t||a1.a9(511,6)===!0||a1.a9(511,9)===!0)p.i(0,511)
t=s.h(0,4)
B.c.af(t==null?0:t,32)
a0=s.h(0,959)
s.h(0,775)
t=A.a6(p,A.u(p).c)
B.a.bz(t)
t=A.D(t,j)
if(a0!=null)s=a0<0||a0>4294967295
else s=!1
if(s)A.d(B.k0)
return new A.iA(a1.b,a1.c,a0,i,t)},
a9(a,b){var t=this.a.a.h(0,a)
if(t==null||(t&B.c.a8(1,b+16))>>>0===0)return null
return(t&B.c.a8(1,b))>>>0!==0},
aD(a,b){var t=this.a.a.h(0,a)
if(t!=null&&t>b){this.e.i(0,a)
return null}return t},
bH(a){var t=this.a.a.h(0,a)
if(t!=null&&t>65536){this.e.i(0,a)
return null}return t},
dD(a,b){var t=this.a.a.h(0,a)
if(t!=null&&t>b){this.e.i(0,a)
return null}return t},
bG(a){return this.dD(a,2147483647)},
dW(a,b,c){var t=this.a.a.h(0,a),s=t==null?null:B.c.af(t,32)
if(s!=null)t=s<b||s>c
else t=!1
if(t){this.e.i(0,a)
return null}return s},
fe(){var t,s,r,q,p,o,n,m,l=this,k=null,j=l.a,i=j.b.h(0,391)
if(i==null){j=j.a.h(0,391)
if((j==null?0:j)!==0)l.e.i(0,391)
return k}j=i.length
if(j===0)return k
if((j&1)===1||j>32768){l.e.i(0,391)
return k}t=A.y(i)
s=j-2
if(new A.M(i,t).n(s)!==0){l.e.i(0,391)
return k}r=A.h([],u.t)
for(j=(j/2|0)-1,q=0;q<j;++q){p=q*2
o=p>s
if(o)A.d(B.b)
n=t.getUint16(p,!0)
if(n!==0)p=n>=56320&&n<=57343
else p=!0
if(p){l.e.i(0,391)
return k}B.a.i(r,n)
if(n>=55296&&n<=56319){++q
if(q>=j){l.e.i(0,391)
return k}p=q*2
o=p>s
if(o)A.d(B.b)
m=t.getUint16(p,!0)
if(m<56320||m>57343){l.e.i(0,391)
return k}B.a.i(r,m)}}return A.ai(r,0,k)},
bF(a){var t=this.a.a.h(0,a)
if(t==null)return null
if(t>16777215){this.e.i(0,a)
return null}return new A.X(A.h([t&255,B.c.T(t,8)&255,B.c.T(t,16)&255],u.t),u.nJ.a(new A.jS()),u.k5).ba(0).toUpperCase()},
fh(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0=this,b1=null,b2=b0.a,b3=b2.a,b4=b3.h(0,320)
b4=B.c.af(b4==null?0:b4,32)
t=b3.h(0,321)
t=B.c.af(t==null?0:t,32)
s=b3.h(0,322)
s=B.c.af(s==null?21600:s,32)
r=b3.h(0,323)
r=B.c.af(r==null?21600:r,32)
if(s-b4<=0||r-t<=0){b0.e.C(0,A.h([320,321,322,323],u.t))
return b1}b2=b2.b
q=b2.h(0,325)
p=b2.h(0,326)
if(q==null){b2=!0
if(p==null){b4=b3.h(0,325)
if((b4==null?0:b4)===0){b2=b3.h(0,326)
b2=(b2==null?0:b2)!==0}}if(b2){b0.e.C(0,A.h([325,326],u.t))
return b1}if(new A.I(b3,A.u(b3).k("I<1>")).J(0,new A.jT()))return b1
o=b0.b
A:{if(1===o||202===o){b2="rect"
break A}if(2===o){b2="roundRect"
break A}if(3===o){b2="ellipse"
break A}if(20===o){b2="line"
break A}b2=b1
break A}return b2==null?b1:new A.fA(A.D(B.og,u.aF),A.D(B.oh,u.dw))}n=b0.cZ(q,325,8,16384)
if(n==null)return b1
b2=u.j0
m=A.h([],b2)
b4=n.b
b0.f=b4
for(t=n.a,s=n.c===4,r=t.a.length,l=r-4,r-=2,k=0;k<b4;++k){if(s){j=k*4
i=j>r
if(i)A.d(B.b)
i=t.b
i.getInt16(j,!0)
j+=2
h=j>r
if(h)A.d(B.b)
i.getInt16(j,!0)
B.a.i(m,new A.dx())
continue}j=k*8
i=j>l
if(i)A.d(B.b)
i=t.b
g=i.getUint32(j,!0)
j+=4
h=j>l
if(h)A.d(B.b)
f=i.getUint32(j,!0)
if(!(g>=2147483648&&g<=2147483775))j=f>=2147483648&&f<=2147483775
else j=!0
if(j){b0.e.i(0,325)
return b1}B.a.i(m,new A.dx())}if(m.length===0)return b1
e=A.h([],u.mk)
d=A.h([],u.nN)
b4=p!=null
c=!b4||p.length===0?b1:b0.cZ(p,326,2,16384)
if(b4&&p.length!==0&&c==null)return b1
b4=c!=null
if(b4&&c.b>0)b=4
else{b3=b3.h(0,324)
b=b3==null?1:b3}if(b>4){b0.e.i(0,324)
return b1}if(b!==4){b3=u.ly
A.D(A.h([B.a.gY(m)],b2),b3)
B.a.i(e,new A.b9())
if(b<=1)for(b4=A.bw(m,1,b1,b3),t=b4.$ti,b4=new A.aH(b4,b4.gl(0),t.k("aH<W.E>")),t=t.k("W.E");b4.t();){s=b4.d
a=A.ae(A.h([s==null?t.a(s):s],b2),!1,b3)
a.$flags=3
B.a.i(e,new A.b9())}else{if(B.c.L(m.length-1,3)!==0)throw A.b(B.dE)
for(k=1;k<m.length;k=a0){a0=k+3
a=A.ae(B.a.aT(m,k,a0),!1,b3)
a.$flags=3
B.a.i(e,new A.b9())}}if(b===1||b===3){A.D(B.cA,b3)
B.a.i(e,new A.b9())}}else{if(!b4||c.b===0)throw A.b(B.j6)
for(b3=c.b,b4=c.a,t=b4.a.length-2,s=u.ly,a1=0,a2=!1,a3=!1,k=0;k<b3;++k){r=k*2
l=r>t
if(l)A.d(B.b)
a4=b4.b.getUint16(r,!0)
a5=a4>>>13
a6=a4&8191
if(a4===45824&&a2&&!a3){B.a.i(d,new A.eh())
continue}if(a5>=5){b0.e.i(0,326)
return b1}if(a3){b0.e.i(0,326)
return b1}a3=!1
if(a5===2){if(a6!==0||a1>=m.length)throw A.b(B.jv)
a7=a1+1
if(!(a1>=0&&a1<m.length))return A.a(m,a1)
a=A.ae(A.h([m[a1]],b2),!1,s)
a.$flags=3
B.a.i(e,new A.b9())
a1=a7
a2=!0}else if(a5<=1){r=a5===1
l=r?3:1
if(!a2||a6*l>m.length-a1)throw A.b(B.jI)
for(a8=0;a8<a6;++a8,a1=a7){a9=r?3:1
a7=a1+a9
a=A.ae(B.a.aT(m,a1,a7),!1,s)
a.$flags=3
B.a.i(e,new A.b9())}}else{r=a5===3
if(r){if(!a2||a6!==1)throw A.b(B.eX)
a=A.ae(B.cA,!1,s)
a.$flags=3
B.a.i(e,new A.b9())}else if(a6!==0)throw A.b(B.jh)
a3=!r}}if(!a3||a1!==m.length)throw A.b(B.hk)}return new A.fA(A.D(e,u.aF),A.D(d,u.dw))},
cZ(a,b,c,d){var t,s,r,q=new A.M(a,A.y(a)),p=q.n(0),o=q.n(2),n=q.n(4)
if(o<p||p>d)throw A.b(B.eA)
t=n===65520
s=t?4:n
if(s===0||a.length!==6+p*s)throw A.b(B.iJ)
t=b===325&&t
if(!(n!==c&&!t))r=t&&this.b===19
else r=!0
if(r){this.e.i(0,b)
return null}r=q.N(0,6,a.length-6)
return new A.az(new A.M(r,A.y(r)),p,s)}}
A.jU.prototype={
$1(a){A.A(a)
return a>=384&&a<=447},
$S:0}
A.jV.prototype={
$1(a){A.A(a)
return a>=448&&a<=511},
$S:0}
A.jW.prototype={
$1(a){A.A(a)
return a>=512&&a<=575},
$S:0}
A.jX.prototype={
$1(a){A.A(a)
return a>=129&&a<=137||a===191},
$S:0}
A.jY.prototype={
$1(a){var t
A.A(a)
t=this.a.a
return t.a.v(a)||t.b.v(a)},
$S:0}
A.jZ.prototype={
$1(a){var t
A.A(a)
t=this.a.a
return t.a.v(a)||t.b.v(a)},
$S:0}
A.jS.prototype={
$1(a){return B.e.bb(B.c.aX(A.A(a),16),2,"0")},
$S:6}
A.jT.prototype={
$1(a){A.A(a)
return a>=327&&a<=334},
$S:0}
A.h1.prototype={}
A.h0.prototype={}
A.lB.prototype={
$1(a){A.A(a)
return a===37||a<32||a===65534||a===65535},
$S:0}
A.kG.prototype={
$1(a){var t
A.A(a)
t=this.a.x1
if(!(a>=0&&a<t.length))return A.a(t,a)
return t[a].Q},
$S:0}
A.kF.prototype={
$0(){return A.h([],u.n)},
$S:62}
A.kH.prototype={
$1(a){var t,s
if(a===10&&!this.a.y.v(a))return B.q
t=this.a
s=t.y.h(0,a)
if((s==null?null:s.d)!==2){t.d.i(0,B.aL)
return B.q}return A.mE(t,a,new A.bB(new A.bz(B.q,this.b),A.m(u.S,u.aV))).b},
$S:23}
A.jk.prototype={}
A.ag.prototype={}
A.lw.prototype={
$1(a){return A.A(a)===0},
$S:0}
A.lt.prototype={
$1(a){return B.e.bb(B.c.aX(A.A(a),16),2,"0")},
$S:6}
A.ll.prototype={
$1(a){var t,s,r,q,p
u.O.a(a)
for(t=["bold","italic","underline","underlineStyle","strike","doubleStrike","smallCaps","allCaps","hidden","fontSize","fontIndex","eastAsianFontIndex","nonAsciiFontIndex","complexScriptFontIndex","color","verticalAlign","position","spacing","kerning"],s=t.length,r=this.a,q=0;q<s;++q){p=t[q]
r.j(0,p,a.h(0,p))}},
$S:64}
A.bX.prototype={}
A.lm.prototype={
$1(a){return(B.c.T(A.A(a),5)&3)===2},
$S:0}
A.k0.prototype={}
A.kK.prototype={
$1(a){return a>=this.a&&a<=this.b},
$S:0}
A.kI.prototype={
$1(a){return this.a.$1(u.oi.a(a).b)},
$S:24}
A.kJ.prototype={
$1(a){return this.a.$1(u.V.a(a).c)},
$S:9}
A.l1.prototype={
$1(a){return a>=this.a&&a<this.b},
$S:0}
A.l_.prototype={
$1(a){return this.a.$1(u.oi.a(a).b)},
$S:24}
A.l0.prototype={
$1(a){return this.a.$1(u.V.a(a).c)},
$S:9}
A.l2.prototype={
$1(a){var t=this.a.p3.h(0,a)
if(t==null)throw A.b(B.dX)
return t},
$S:67}
A.kL.prototype={
$0(){return A.h([],u.lP)},
$S:68}
A.kM.prototype={
$1(a){var t=u.C.a(a).b
return t===B.M||t===B.aG},
$S:5}
A.kN.prototype={
$2(a,b){var t=u.C
return B.c.U(t.a(a).c,t.a(b).c)},
$S:15}
A.kZ.prototype={
$1(a){var t,s,r,q,p=this.a,o=p.length
for(t=o,s=0;s<t;){r=B.c.D(s+t,2)
if(!(r<o))return A.a(p,r)
q=p[r]
if(a<q.c)t=r
else if(a>=q.d)s=r+1
else return q.a}return null},
$S:71}
A.kR.prototype={
$2(a,b){var t=u.g
return B.c.U(t.a(a).c,t.a(b).c)},
$S:72}
A.kS.prototype={
$1(a){return u.g.a(a).c===0},
$S:3}
A.kT.prototype={
$1(a){return this.a.q(0,new A.v(this.b.c,u.g.a(a).a))},
$S:3}
A.kU.prototype={
$1(a){return u.g.a(a).c===0},
$S:3}
A.kV.prototype={
$1(a){return u.C.a(a).a===this.a.b},
$S:5}
A.kW.prototype={
$1(a){return u.V.a(a).b===this.a.b},
$S:9}
A.kX.prototype={
$1(a){return this.a.c+A.A(a)},
$S:1}
A.kY.prototype={
$1(a){var t
A.A(a)
t=this.a.R
t===$&&A.f()
if(!(a>=0&&a<t.length))return A.a(t,a)
t=t[a]
return t>=19&&t<=21&&!this.b.q(0,a)},
$S:0}
A.kO.prototype={
$1(a){return u.g.a(a).a===this.a.e},
$S:3}
A.kP.prototype={
$1(a){var t,s
u.g.a(a)
t=this.a.$1(a.b)
s=!0
if(t!=null)if(this.b.i(0,t)){s=a.d
s=(s==null?0:s)!==0}return s},
$S:3}
A.kQ.prototype={
$1(a){return u.g.a(a).a!==this.a.e},
$S:3}
A.l4.prototype={
$2(a,b){var t=u.C
return B.c.U(t.a(a).c,t.a(b).c)},
$S:15}
A.k3.prototype={
hC(){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4=this
b4.h7()
s=b4.a
if(s.y.c.length!==0)b4.d.i(0,B.i)
r=s.f
r===$&&A.f()
if(r===0){t=A.op(s,!0).ec(B.oc)
r=b4.d
q=A.a6(r,A.u(r).c)
B.a.ac(q,new A.ke())
r=A.D(q,u._)
p=s.r
o=s.w
n=s.x
return A.nD(B.cB,B.oo,B.op,s.y,o,p,B.oq,B.or,n,null,t,B.os,B.ot,"","",B.cz,B.o6,B.o7,B.o8,r)}p=new Uint16Array(r)
b4.R!==$&&A.aK()
b4.R=p
for(o=s.as,n=o.length,m=0;m<o.length;o.length===n||(0,A.w)(o),++m){l=o[m]
k=l.a
if(k>=r)break
j=l.b
if(!(j<r))j=r
for(i=l.d,h=l.c,g=k;g<j;++g){f=i?1:2
e=h+(g-k)*f
f=s.b
if(i){f===$&&A.f()
if(e>=0)d=e>f.a.length-1
else d=!0
if(d)A.d(B.b)
f=f.a
if(!(e>=0&&e<f.length))return A.a(f,e)
c=f[e]}else{f===$&&A.f()
if(e>=0)d=e>f.a.length-2
else d=!0
if(d)A.d(B.b)
c=f.b.getUint16(e,!0)}if(i){f=B.ab.h(0,c)
if(f==null)f=c}else f=c
if(!(g<r))return A.a(p,g)
p[g]=f}}A.dc(p)
A.ru(b4)
A.rw(b4)
b=A.rs(b4)
A.rV(b4)
A.rt(b4)
r=A.ol(b4,!1)
b4.w!==$&&A.aK()
b4.w=r
r=A.ol(b4,!0)
b4.x!==$&&A.aK()
b4.x=r
r=u.aI.a(A.rv(b4))
b4.aW!==$&&A.aK()
b4.aW=r
p=u.S
o=A.z(p)
n=r.length
p=A.bw(r,0,A.lP(n===0?0:n-1,"count",p),A.N(r).c)
n=p.$ti
p=new A.aH(p,p.gl(0),n.k("aH<W.E>"))
n=n.k("W.E")
while(p.t()){i=p.d
o.i(0,(i==null?n.a(i):i).e)}u.nO.a(o)
b4.aJ!==$&&A.aK()
b4.aJ=o
A.rz(b4)
A.rL(b4)
A.rr(b4)
A.ou(b4,!1)
A.ou(b4,!0)
A.rN(b4)
A.rO(b4)
A.ov(b4,!1)
A.ov(b4,!0)
A.rR(b4)
p=s.e
p===$&&A.f()
a=b4.dF(0,p,"main")
A.rQ(b4)
t=null
try{t=A.op(s,!0).ec(b4.x2)}catch(a0){if(A.a4(a0) instanceof A.c){t=B.m0
p=b4.d
p.i(0,B.co)
p.i(0,B.aM)}else throw a0}try{A.rJ(b4,t)}catch(a0){if(A.a4(a0) instanceof A.c){B.a.bv(b4.R8,new A.kf())
B.a.W(b4.ry)
A.mC(b4,!1)
A.mC(b4,!0)
b4.d.i(0,B.cl)}else throw a0}p=b4.xr
o=b4.x1
n=s.w
i=A.qX(t)
h=A.qm(o)
f=A.h([a],u.mU)
for(d=b4.R8,a1=d.length,m=0;m<d.length;d.length===a1||(0,A.w)(d),++m)f.push(d[m].e)
a2=new A.ic(p,n,i,h).hG(f)
a3=B.a.gY(a2)
for(n=a2.length,a4=0;a4<d.length;a4=a6){a5=d[a4]
a6=a4+1
if(!(a6<n))return A.a(a2,a6)
B.a.j(d,a4,new A.aZ(a5.a,a5.b,a5.c,a5.d,a5.e,a5.f,a5.w,a5.x))}n=b4.d
q=A.a6(n,A.u(n).c)
B.a.ac(q,new A.kg())
n=A.D(a,u.m)
r=A.D(r,u.bZ)
i=b4.dI(a)
h=A.D(q,u._)
d=A.D(d,u.C)
f=A.D(b4.RG,u.dW)
a1=A.D(b4.rx,u.js)
a7=A.D(b4.ry,u.pj)
a8=A.D(b4.to,u.oi)
o=A.D(o,u.V)
p=A.D(p,u.H)
a9=b4.aP
a9=A.D(new A.ba(a9,A.u(a9).k("ba<2>")),u.o)
b0=t
b1=s.r
b2=s.w
b3=s.x
return A.nD(n,a8,a1,s.y,b2,b1,o,A.D(b4.at,u.oy),b3,b,b0,f,p,i,a3,r,d,a9,a7,h)},
dF(a,b,c){var t,s,r,q,p,o,n,m,l,k,j,i,h,g=this
if(a===b)return B.cB
if(a>0){t=g.R
t===$&&A.f()
s=a-1
if(!(s<t.length))return A.a(t,s)
s=t[s]
t=s>=55296&&s<=56319}else t=!1
if(!t){t=g.R
t===$&&A.f()
s=b-1
if(!(s>=0&&s<t.length))return A.a(t,s)
s=t[s]
t=s>=55296&&s<=56319}else t=!0
if(t)throw A.b(B.ea)
r=g.x1.length
A.rp(g,a,b,c)
A.rF(g,r)
g.k4=A.rq(g,r)
t=g.dy
B.a.W(t)
q=A.h([],u.jU)
for(p=a,o=p;p<b;++p){s=g.R
s===$&&A.f()
if(!(p>=0&&p<s.length))return A.a(s,p)
n=s[p]
s=!0
if(n!==13)if(n!==7)if(n===12){s=g.aJ
s===$&&A.f()
s=s.q(0,p+1)}else s=!1
if(s){m=p+1
B.a.i(q,new A.dM([o,p,m,n,A.oz(g,o,m)]))
if(++g.db>5e4)throw A.b(B.bo)
o=m}}if(o<b){if(++g.db>5e4)throw A.b(B.bo)
B.a.i(q,new A.dM([o,b,b,0,A.oz(g,o,b)]))}s=g.al
if(new A.ba(s,A.u(s).k("ba<2>")).J(0,new A.k9())){s=A.h([],u.p8)
for(l=q.length,k=0;k<q.length;q.length===l||(0,A.w)(q),++k){j=q[k].a
s.push(new A.d0(new A.aa(B.o9,B.m8,null,null,null,j[0],j[2]),j[4].c,j[3]))}i=A.t_(g,A.oB(g,s))}else i=B.oK
s=A.h([],u.p8)
for(l=q.length,k=0;k<q.length;q.length===l||(0,A.w)(q),++k){j=q[k].a
h=j[0]
s.push(g.fp(h,j[1],j[2],j[3],j[4],i.h(0,h)))}if(t.length!==0)throw A.b(B.i3)
A.rB(g)
return A.oB(g,s)},
dI(a){var t,s=new A.a_("")
new A.kb(s).$2(u.Q.a(a),0)
t=s.a
return t.charCodeAt(0)==0?t:t},
h7(){var t,s,r,q,p=this.a
if(p.ax)this.d.i(0,B.i)
p=p.a
p===$&&A.f()
p=p.a
p===$&&A.f()
p=p.cB(p.gaF())
t=p.length
s=this.d
r=0
for(;r<t;++r){q=p[r].b
if(B.pu.q(0,q.toUpperCase()))s.i(0,B.nt)
if(q==="ObjectPool")s.i(0,B.aM)}},
co(a0,a1,a2){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a=this
if(a1>16)throw A.b(B.ey)
t=a2?new A.kd(a):null
s=A.f6(a0,a.c,t,!0)
t=u.G
r=A.h([],t)
q=new A.kc(a,r)
for(p=a1+1,o=a.r,n=a.f,m=a.a,l=0;l<s.length;++l){k=s[l]
j=k.a
i=j===26182
if(i&&l!==0)continue
if(!i&&j!==25707&&j!==26181){q.$1(A.h([k],t))
continue}h=k.b
g=0>h.a.length-4
if(g)A.d(B.b)
f=h.b.getUint32(0,!0)
e=m.gaa()
h=f>e.a.length-2
if(h)A.d(B.b)
d=e.b.getUint16(f,!0)
i=j===25707||i
if(i&&d<10)throw A.b(B.jg)
c=n.h(0,f)
if(c!=null){q.$1(c)
if(i)break
continue}if(!o.i(0,f))throw A.b(B.iN)
j=f+2
h=j>e.a.length-d
if(h)A.d(B.b)
b=a.fR(A.B(e.a,j,j+d),p)
o.Z(0,f)
n.j(0,f,b)
q.$1(b)
if(i)break}return r},
b6(a){return this.co(a,0,!1)},
fR(a,b){return this.co(a,b,!1)},
ck(a){return this.e.am(a.e,new A.ka(this,a))},
fp(d4,d5,d6,d7,d8,d9){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8,b9,c0,c1,c2,c3,c4,c5=this,c6=null,c7="styleIndex",c8="special",c9="symbolCharacterCode",d0={},d1=d6>d4?d6-1:d4,d2=new A.k8(c5,d9),d3=d9==null
if(d3)t=d8.c
else{s=d8.a
r=A.aN(d2.$1(s).a,u.N,u.X)
r.j(0,c7,s)
t=r}if(!d3)A.d9(d8.b,t,c5.c,c5.d,!0,new A.k5(c5,d9))
q=A.t(t.h(0,c7))
if(q==null)q=d8.a
d3=c5.y
s=d3.h(0,q)
if((s==null?c6:s.d)!==1)d3=!(q===0&&!d3.v(0))
else d3=!1
if(d3){c5.d.i(0,B.aL)
t.j(0,c7,0)
q=0}p=A.om(c5,t,d2.$1(q).b)
o=c5.bI(t,q)
n=A.rE(c5,t)
m=d7===13||d7===12||d7===7?A.rD(c5,d1,p):c6
l=A.h([],u.oL)
d0.a=null
k=new A.k6(d0,c5,l)
for(d3=c5.dy,s=c5.p2,r=c5.p4,j=c5.p3,i=c5.d,h=c5.as,g=c5.p1,f=c5.ok,e=c5.k2,d=c5.a,c=d4;c<d5;){b={}
a=d.b2(c)
a0=a.d
a1=a0?1:2
a2=a.c+(c-a.a)*a1
a1=c5.w
a1===$&&A.f()
a3=a1.cw(a2)
a4=A.or(c5,c,p)
a0=a0?1:2
a5=c+B.c.V(a3.b-a2,a0)
a6=a.b
if(a5>a6)a5=a6
if(a5>d5)a5=d5
if(a5<=c)throw A.b(B.b7)
if(a5<d5){a0=c5.R
a0===$&&A.f()
a1=a5-1
if(!(a1>=0&&a1<a0.length))return A.a(a0,a1)
a1=a0[a1]
a0=a1>=55296&&a1<=56319}else a0=!1
if(a0){++a5
i.i(0,B.i)}a7=c5.bh(a4)
a8=J.k(a4.h(0,"inserted"),!0)
a9=J.k(a4.h(0,"deleted"),!0)
b0=a8?A.bY(c5,a4,"insertion",c6):c6
b1=a9?A.bY(c5,a4,"deletion",c6):c6
b2=b1==null?b0:b1
a0=b2==null
b3=a0?c6:b2.a
b4=a0?c6:b2.b
b5=A.os(c5,a4)
b6=A.t(a4.h(0,"formattingSaveId"))
if(J.k(a4.h(0,c8),!0)||J.k(a4.h(0,"object"),!0)||J.k(a4.h(0,"ole2"),!0)||a4.h(0,"pictureLocation")!=null)c5.eS(c,a5,a4,new A.c7(a7.x,a8,a9,b3,b4,b0,b1))
b.a=b.b=c
b.c=null
b7=new A.a_("")
b8=new A.k7(d0,b,b7,a7,a8,a9,b3,b4,b0,b1,b5,b6,k)
for(a0=a7.x,a1=!a0;c<a5;){b9=c5.R
b9===$&&A.f()
if(!(c>=0&&c<b9.length))return A.a(b9,c)
c0=b9[c]
A.rA(c5,c,c0,a4,a0)
if(s.q(0,c)){r.j(0,c,a7)
j.j(0,c,new A.c7(!a1||B.a.q(d3,!1),a8,a9,b3,b4,b0,b1))}c1=c0===19
if(c1||c0===20||c0===21){b8.$0()
i.i(0,B.nE)
if(c1){if(d3.length>=64)throw A.b(B.bm)
B.a.i(d3,!1)}else{b9=d3.length
if(b9===0)throw A.b(B.iQ)
if(c0===20){if(B.a.gK(d3))throw A.b(B.k4)
B.a.j(d3,d3.length-1,!e.q(0,c))}else{if(0>=b9)return A.a(d3,-1)
d3.pop()}}++c
continue}if(B.a.q(d3,!1)){if(c0===40&&J.k(a4.h(0,c8),!0)&&a4.h(0,c9)!=null)i.i(0,B.i)
b8.$0();++c
continue}c1=c0===40
if(c1&&a4.h(0,c9)!=null&&!J.k(a4.h(0,c8),!0))i.i(0,B.i)
c2=c6
if(J.k(a4.h(0,c8),!0)&&a4.h(0,c9)!=null)if(c1){c3=A.A(a4.h(0,"symbolFontIndex"))
if(c3<0||c3>=h.length)throw A.b(B.dt)
if(!(c3>=0&&c3<h.length))return A.a(h,c3)
c2=new A.fE(h[c3],A.A(a4.h(0,c9)),c3)
c2.gea()}else i.i(0,B.i)
if(!J.k(c2,b.c)){b8.$0()
b.c=c2}c4=-1
switch(c0){case 1:i.i(0,B.co)
break
case 2:if(!f.q(0,c))i.i(0,B.nF)
break
case 5:if(!g.q(0,c))i.i(0,B.cp)
break
case 8:i.i(0,B.aM)
break
case 10:case 11:c4=10
break
case 30:c4=8209
break
case 31:c4=173
break
default:if(c0<32&&c0!==9&&c0!==12&&c0!==14)i.i(0,B.i)
else c4=c0}if(b.c!=null)c4=65532
if(c4<0){b8.$0();++c
continue}if(b7.a.length===0)b.b=c
c1=A.L(c4)
b7.a+=c1;++c
if(c0>=55296&&c0<=56319){if(!(c<b9.length))return A.a(b9,c)
b9=A.L(b9[c])
b7.a+=b9;++c}b.a=c}b8.$0()}if(m!=null)A.oq(c5,d1,m.a.x)
k.$0()
d3=A.D(l,u.ek)
s=A.rC(c5,t)
A.t(t.h(0,"paragraphSaveId"))
return new A.d0(new A.aa(d3,o,n,s,m,d4,d6),t,d7)},
eS(a1,a2,a3,a4){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0
u.O.a(a3)
t=this.k4
s=t.length
for(r=s,q=0;q<r;){p=B.c.D(q+r,2)
if(!(p<s))return A.a(t,p)
if(t[p].b<=a1)q=p+1
else r=p}for(t=this.x2,o=a4.b,n=a4.c,m=a4.d,l=a4.e,k=a4.f,j=a4.r,i=q,h=a1;h<a2;h=b){g=this.k4
f=g.length
if(i<f){if(!(i>=0))return A.a(g,i)
e=g[i]}else e=null
g=e==null
d=!g&&e.a<=h
if(g)c=a2
else c=d?e.b:e.a
b=c<a2?c:a2
if(t.length>=2e5||b<=h)throw A.b(B.js)
g=A.t(a3.h(0,"pictureLocation"))
f=J.k(a3.h(0,"special"),!0)
J.k(a3.h(0,"object"),!0)
a=J.k(a3.h(0,"ole2"),!0)
a0=J.k(a3.h(0,"data"),!0)
B.a.i(t,new A.bm(h,b,g,f,a,a0,d?new A.c7(!0,o,n,m,l,k,j):a4))
if(d&&b===e.b)++i}},
bI(a2,a3){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1
u.O.a(a2)
t=a3>=1&&a3<=9?a3-1:A.t(a2.h(0,"outline"))
s=A.t(a2.h(0,"listId"))
r=A.oo(this,a2)
q=s===-2047||r===12?0:s
p=A.b5(a2.h(0,"widowControl"))
o=J.k(a2.h(0,"suppressAutoHyphens"),!0)
J.k(a2.h(0,"suppressLineNumbers"),!0)
J.k(a2.h(0,"contextualSpacing"),!0)
J.k(a2.h(0,"mirrorIndents"),!0)
n=J.k(a2.h(0,"rightToLeft"),!0)
J.k(a2.h(0,"spaceBeforeAuto"),!0)
J.k(a2.h(0,"spaceAfterAuto"),!0)
A.b5(a2.h(0,"kinsoku"))
A.b5(a2.h(0,"wordWrap"))
A.b5(a2.h(0,"overflowPunctuation"))
A.b5(a2.h(0,"autoSpaceEastAsianLatin"))
A.b5(a2.h(0,"autoSpaceEastAsianNumbers"))
A.tN(a2)
A.t9(this.y.h(0,a3))
m=t!=null&&t<9?t+1:null
switch(a2.h(0,"alignment")){case 1:l=B.az
break
case 2:l=B.aA
break
case 3:l=B.aB
break
case 4:l=B.U
break
default:l=B.L
break}k=A.t(a2.h(0,"leftIndent"))
if(k==null)k=0
j=A.t(a2.h(0,"rightIndent"))
if(j==null)j=0
i=A.t(a2.h(0,"firstIndent"))
if(i==null)i=0
h=A.t(a2.h(0,"before"))
if(h==null)h=0
g=A.t(a2.h(0,"after"))
if(g==null)g=0
f=A.t(a2.h(0,"lineSpacing"))
e=J.k(a2.h(0,"lineMultiple"),!0)
d=J.k(a2.h(0,"keepNext"),!0)
c=J.k(a2.h(0,"keepTogether"),!0)
b=J.k(a2.h(0,"pageBreakBefore"),!0)
a=q==null||q===0?null:r
a0=u.gt.a(a2.h(0,"tabs"))
if(a0==null)a0=B.aQ
a1=u.b1.a(a2.h(0,"borders"))
if(a1==null)a1=B.cK
return new A.fC(new A.fB(p!==!1,o,n),a3,m,l,k,j,i,h,g,f,e,d,c,b,q,a,a0,a1,u.g6.a(a2.h(0,"shading")))},
d3(a0,a1){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a=this
u.O.a(a0)
t=new A.k4(a,a0,a1)
s=J.k(a0.h(0,"bold"),!0)
r=J.k(a0.h(0,"italic"),!0)
q=J.k(a0.h(0,"underline"),!0)
p=A.da(a0.h(0,"underlineStyle"))
o=J.k(a0.h(0,"strike"),!0)
n=J.k(a0.h(0,"doubleStrike"),!0)
m=J.k(a0.h(0,"smallCaps"),!0)
l=J.k(a0.h(0,"allCaps"),!0)
k=J.k(a0.h(0,"hidden"),!0)
j=t.$2("fontIndex",a.ay)
i=t.$2("nonAsciiFontIndex",a.CW)
h=t.$2("eastAsianFontIndex",a.ch)
g=t.$2("complexScriptFontIndex",a.cx)
f=A.t(a0.h(0,"fontSize"))
e=A.t(a0.h(0,"kerning"))
if(e==null)e=0
d=A.da(a0.h(0,"color"))
c=A.da(a0.h(0,"highlight"))
switch(a0.h(0,"verticalAlign")){case 1:b=B.cj
break
case 2:b=B.ck
break
default:b=B.ci
break}return A.nC(l,s,d,n,j,f,k,c,r,e,A.t(a0.h(0,"position")),new A.el(i,h,g),m,A.t(a0.h(0,"spacing")),o,q,p,b)},
bh(a){return this.d3(a,!0)}}
A.ke.prototype={
$2(a,b){var t=u._
return B.c.U(t.a(a).a,t.a(b).a)},
$S:26}
A.kf.prototype={
$1(a){var t=u.C.a(a).b
return t===B.bV||t===B.aH},
$S:5}
A.kg.prototype={
$2(a,b){var t=u._
return B.c.U(t.a(a).a,t.a(b).a)},
$S:26}
A.k9.prototype={
$1(a){u.f0.a(a)
return a.a.length!==0||a.b.length!==0||a.c.a!==0||a.d.a!==0},
$S:104}
A.kb.prototype={
$2(a,b){var t,s,r,q,p,o,n,m,l,k,j,i
u.Q.a(a)
if(b>63)throw A.b(B.J)
for(t=this.a,s=b+1,r=0;r<a.length;++r){if(r!==0)t.a+="\n"
q=a[r]
p=q instanceof A.aa
o=p?q.c:null
if(p){for(p=o.length,n=0;n<p;++n){m=o[n]
if(!m.e.x)t.a+=m.c}continue}p=q instanceof A.aF
l=p?q.c:null
if(p)for(p=l.length,k=0;k<p;++k){if(k!==0)t.a+="\n"
for(j=0;i=l[k].a,j<i.length;++j){if(j!==0)t.a+="\t"
i=i[j]
this.$2(i.b,s)}}}},
$S:13}
A.kd.prototype={
$0(){var t=this.a.d
t.i(0,B.aK)
t.i(0,B.i)},
$S:7}
A.kc.prototype={
$1(a){var t,s,r,q
u.A.a(a)
t=a.length
s=this.b
if(t>1e5-s.length)throw A.b(B.ba)
r=this.a.c
q=r.c
if(t>2e6-q)A.d(B.ba)
r.c=q+t
B.a.C(s,a)},
$S:76}
A.ka.prototype={
$0(){var t,s,r,q=this.b.e
if(q===0)return B.n
if((q&1)===1){t=this.a
s=t.a.at
q=q>>>1
if(!(q<s.length))return A.a(s,q)
return t.b6(s[q])}r=B.oF.h(0,q>>>1&127)
if(r==null){this.a.d.i(0,B.i)
return B.n}q=new Uint8Array(A.a0(A.h([q>>>8],u.t)))
return A.h([new A.ag(r,new A.M(q,A.y(q)))],u.G)},
$S:27}
A.k8.prototype={
$1(a){var t=this.b,s=this.a
return t==null?A.d6(s,a,0):A.mE(s,a,t)},
$S:28}
A.k5.prototype={
$1(a){return A.ok(this.a,a,this.b)},
$S:23}
A.k6.prototype={
$0(){var t,s,r,q,p,o,n,m,l,k=this.a,j=k.a
if(j==null)return
if(++this.b.cy>2e5)throw A.b(B.e7)
t=j.a
s=j.b
r=j.as.a
q=j.c
p=j.d
o=j.e
n=j.w
m=j.x
l=j.y
B.a.i(this.c,new A.c9(t,s,r.charCodeAt(0)==0?r:r,j.Q,q,p,o,n,m,l))
k.a=null},
$S:7}
A.k7.prototype={
$0(){var t,s,r,q,p,o=this,n=o.c,m=n.a
if(m.length===0)return
t=m.charCodeAt(0)==0?m:m
n.a=""
n=o.a
s=n.a
if(s!=null){m=o.b
m=s.b===m.b&&s.c.ag(0,o.d)&&J.k(s.Q,m.c)&&s.d===o.e&&s.e===o.f&&s.f==o.r&&J.k(s.r,o.w)&&J.k(s.w,o.x)&&J.k(s.x,o.y)&&J.k(s.y,o.z)&&s.z==o.Q}else m=!1
if(m){s.as.a+=t
s.b=o.b.a
return}o.as.$0()
m=o.b
r=m.b
q=m.a
m=m.c
p=new A.a_("")
p.a=t
n.a=new A.k_(r,q,o.d,o.e,o.f,o.r,o.w,o.x,o.y,o.z,o.Q,m,p)},
$S:7}
A.k4.prototype={
$2(a,b){var t,s=this,r=A.t(s.b.h(0,a))
if(r==null)r=s.c?b:null
if(r!=null)if(r>=0&&r<s.a.as.length){t=s.a.as
if(r>>>0!==r||r>=t.length)return A.a(t,r)
return t[r]}else{t=s.a
if(t.as.length!==0)t.d.i(0,B.i)}return null},
$S:79}
A.d0.prototype={}
A.k_.prototype={}
A.lp.prototype={
$1(a){A.A(a)
return a<-31680||a>31680},
$S:0}
A.lq.prototype={
$0(){return B.a.gY(this.a)},
$S:8}
A.lJ.prototype={
$1$1(a,b){var t,s,r,q,p,o,n,m,l,k=this,j=k.a,i=b.k("H<e,0>?").a(j.h(0,a))
if(i==null)return
t=u.z
t=A.m(t,t)
for(s=i.gaO(),s=s.gE(s),r=k.b,q=k.c,p=k.d,o=q+p,n=k.e;s.t();){m=s.gA()
l=m.a
if(l<r)if(l<q)t.j(0,l,m.b)
else if(l>=o)t.j(0,l+n-p,m.b)}j.j(0,a,A.V(t,u.S,b))},
$1(a){return this.$1$1(a,u.z)},
$S:80}
A.hj.prototype={}
A.l6.prototype={
$1(a){var t,s,r
u.f.a(a)
t=a.d
s=t==null?null:t.a
if(s!=null){t=s.c
r=a.c
t=t!==(r==null?a.b:r)}else t=!1
return t},
$S:16}
A.l7.prototype={
$1(a){return B.a.J(A.f3(this.a,A.A(a)),new A.l5())},
$S:0}
A.l5.prototype={
$1(a){var t
u.o.a(a)
t=a.r
if(!t.gai(t)){t=a.x
t=t.gai(t)}else t=!0
return t},
$S:82}
A.l8.prototype={
$1(a){u.dx.a(a)
return a.a===0||a.b.b},
$S:83}
A.dN.prototype={}
A.bB.prototype={}
A.hg.prototype={}
A.l9.prototype={
$2(a,b){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c=u.A
c.a(a)
t=A.h([],u.G)
s=A.m(u.hC,c)
r=b?50790:51845
for(c=a.length,q=this.a,p=q.d,q=q.c,o=0;o<a.length;a.length===c||(0,A.w)(a),++o){n=a[o]
A.lM(n,b?1:2,!1,null)
m=n.a
if(m!==r){if(A.p_(n,b)){if(m===10764)p.i(0,B.i)
B.a.i(t,n)}else p.i(0,B.i)
continue}l=n.b
m=l.a
k=m.length
if(k<2)throw A.b(B.fe)
j=l.b.getUint16(0,!0)
if(j===0||j>2048||(j&j-1)!==0)throw A.b(B.dW)
i=B.c.gbN(j)-1
if(!(i>=0&&i<12))return A.a(B.a8,i)
h=B.a8[i]
i=k-2
k=2>k-i
if(k)A.d(B.b)
g=A.f6(A.B(m,2,2+i),q,null,!1)
f=s.am(h,new A.la())
for(m=g.length,k=J.bf(f),e=0;e<g.length;g.length===m||(0,A.w)(g),++e){d=g[e]
A.lM(d,b?1:2,!0,null)
if(A.p_(d,b)){if(d.a===10764)p.i(0,B.i)
k.i(f,d)}else p.i(0,B.i)}}return new A.v(t,s)},
$S:84}
A.la.prototype={
$0(){return A.h([],u.G)},
$S:27}
A.lg.prototype={
$1(a){return this.a.v(u.ez.a(a).b)},
$S:85}
A.lh.prototype={
$1(a){return this.a.v(u.f3.a(a).b)},
$S:86}
A.lc.prototype={
$1(a4){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3=this
for(t=B.a.gE(u.Q.a(a4)),s=new A.bQ(t,u.dN),r=u.np,q=u.b,p=a3.c,o=a3.a,n=u.S,m=a3.b,l=u.it;s.t();)for(k=l.a(t.gA()).c,j=k.length,i=0;i<j;++i){h=k[i]
for(g=h.a,f=g.length,e=h.f,d=0;d<f;++d){c=g[d]
b={}
b.a=null
if(e!=null){b.a=e
a=A.oy(o,h,i,k,d)
a0=m.am(new A.v(e,B.a.bs(a,0,new A.ld(),n)),new A.le(b,o,a))
a1=B.a.gE(c.b)
a2=new A.bQ(a1,r)
while(a2.t())p.j(0,q.a(a1.gA()).a,a0)}a3.$1(c.b)}}},
$S:87}
A.ld.prototype={
$2(a,b){return(A.A(a)|B.c.a8(1,u.hC.a(b).a))>>>0},
$S:88}
A.le.prototype={
$0(){var t,s,r,q,p,o,n,m=this.b,l=A.f3(m,this.a.a),k=u.N,j=u.X,i=A.m(k,j),h=A.m(k,j),g=new A.lf(i,m,h)
for(k=l.length,m=m.al,t=0;j=l.length,t<j;l.length===k||(0,A.w)(l),++t){s=m.h(0,l[t].a)
g.$2(s.a,s.b)}for(k=this.c,r=k.length,t=0;t<k.length;k.length===r||(0,A.w)(k),++t,j=o){q=k[t]
for(p=0;o=l.length,p<o;l.length===j||(0,A.w)(l),++p){s=m.h(0,l[p].a)
o=s.c.h(0,q)
if(o==null)o=B.n
n=s.d.h(0,q)
g.$2(o,n==null?B.n:n)}}return new A.bB(new A.bz(i,h),A.m(u.S,u.aV))},
$S:89}
A.lf.prototype={
$2(a,b){var t,s,r=u.A
r.a(a)
r.a(b)
r=this.b
t=r.c
r=r.d
A.d9(a,this.a,t,r,!0,null)
s=this.c
A.f4(b,s,A.aN(s,u.N,u.X),t,r,null,!0,null)},
$S:90}
A.lb.prototype={
$1(a){var t,s,r,q,p,o,n,m,l,k,j=this
if(a===4095)return j.a.a
t=j.a
s=t.b
r=s.h(0,a)
if(r!=null)return r
q=j.b
if(!q.i(0,a)||q.a>64)throw A.b(B.du)
p=j.c
o=p.y.h(0,a)
if(o==null){if(a===0||a===10)return t.a
throw A.b(B.eW)}t=o.d
if(t!==1&&t!==2)throw A.b(B.jY)
n=j.$1(o.c)
t=u.N
m=u.X
l=A.aN(n.a,t,m)
k=n.b
m=A.aN(k,t,m)
t=o.b
if(t>=1&&t<=9)l.j(0,"outline",t-1)
t=p.c
p=p.d
A.d9(o.e,l,t,p,!0,null)
A.f4(o.f,m,k,t,p,null,!0,null)
q.Z(0,a)
m=new A.bz(l,m)
s.j(0,a,m)
return m},
$S:28}
A.li.prototype={
$1(a){var t=a.b,s=A.t(t.h(0,"tableDepth"))
if(s==null)t=J.k(t.h(0,"inTable"),!0)?1:0
else t=s
return t},
$S:91}
A.lj.prototype={
$1(f6){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8,b9,c0,c1,c2,c3,c4,c5,c6,c7,c8,c9,d0,d1,d2,d3,d4,d5,d6,d7,d8,d9,e0,e1,e2,e3,e4,e5,e6,e7=this,e8=null,e9="innerRowEnd",f0="innerCellEnd",f1="rowHeader",f2="tableAutoFit",f3="tableStyleId",f4="tableMargins",f5="cellAlignment"
if(f6>63||e7.a.a>=e7.b.length)throw A.b(B.J)
t=e7.b
s=e7.a
r=s.a
if(!(r<t.length))return A.a(t,r)
q=t[r].a.a
p=A.h([],u.aB)
o=s.a
n=A.h([],u.mU)
r=u.Y
m=A.h([],r)
for(l=e7.d,k=f6>1,j=f6===1,i=e7.c,h=l.d,g=u.r,f=u.dI,e=l.a,d=u.d,c=u.I,b=u.cM,a=u.z,a0=u.bn,a1=u.mV,a2=u.F,a3=u.m,a4=u.cR,a5=u.b,a6=u.hX,a7=u.q,a8=f6+1,a9=q,b0=e8,b1=a9;b2=s.a,b2<t.length;){b3=t[b2]
b4=i.$1(b3)
if(b4<f6)break
if(b4>f6){B.a.i(m,e7.$1(a8))
continue}++s.a
b5=b3.b
b6=b3.a
b1=b6.b
b7=j?J.k(b5.h(0,"rowEnd"),!0):J.k(b5.h(0,e9),!0)
if(j)b8=b3.c===7&&!b7
else b8=J.k(b5.h(0,f0),!0)&&!b7
b2=!0
if(!(k&&b3.c===7)){if(j)b9=J.k(b5.h(0,f0),!0)||J.k(b5.h(0,e9),!0)
else b9=!1
if(!b9)if(b7||b8){b2=j?7:13
b2=b3.c!==b2}else b2=!1}if(b2)throw A.b(B.e4)
if(b7){if(b6.c.length!==0||m.length!==0||n.length===0)throw A.b(B.iS)
c0=a7.a(b5.h(0,"tableDefinition"))
if(c0==null||c0.b.length!==n.length)throw A.b(B.hg)
b2=b0==null
if(!b2&&!A.tV(b0,b5)){s.a=o
B.a.W(n)
m=A.h([],r)
b1=a9
break}if(b2)b0=b5
b2=A.b5(b5.h(0,f1))
b9=A.rU(l,b5)
c1=A.oY(b5)
c2=J.k(b5.h(0,f2),!0)
c3=A.t(b5.h(0,"tableOrigin"))
if(c3==null)c3=B.a.gY(c0.a)
c4=A.ox(l,A.t(b5.h(0,f3)))
c5=A.t(b5.h(0,"tableStyleOptions"))
if(c5==null)c5=1536
c6=A.t(b5.h(0,"tableGapHalf"))
if(c6==null)c6=0
c7=A.t(b5.h(0,"tableRowHeight"))
c8=A.b5(b5.h(0,"tableCantSplit"))
if(c8==null)c8=A.b5(b5.h(0,"tableCantSplit90"))
c9=a6.a(b5.h(0,"tableBorders"))
if(c9==null)c9=B.E
d0=a0.a(b5.h(0,f4))
if(d0==null)d0=B.y
if(J.k(b5.h(0,f1),!0))d1=p.length===0||B.a.gK(p).b
else d1=!1
d2=[]
for(d3=c0.b,d4=c0.c,d5=c0.a,d6=0;d6<n.length;d6=d9){d7=A.ae(n[d6],!1,a3)
d7.$flags=3
if(!(d6<n.length))return A.a(n,d6)
d8=A.ae(new A.eE(n[d6],a4),!1,a5)
d8.$flags=3
d9=d6+1
e0=d5.length
if(!(d9<e0))return A.a(d5,d9)
e1=d5[d9]
if(!(d6<e0))return A.a(d5,d6)
e0=d5[d6]
e2=d6<d4.length?d4[d6]:B.x
e3=a2.a(b5.h(0,f5))
if((e3==null?e8:e3.h(0,d6))==null)e3=e8
else{e3=a1.a(b5.h(0,f5)).h(0,d6)
e3.toString
if(!(e3>=0&&e3<3))return A.a(B.a9,e3)
e3=B.a9[e3]}e4=A.m(a,a)
e5=a0.a(b5.h(0,f4))
if(e5!=null)e4.C(0,e5)
e5=b.a(b5.h(0,"cellMargins"))
e5=e5==null?e8:e5.h(0,d6)
if(e5!=null)e4.C(0,e5)
e2=A.bC(e2,new A.aw(e8,B.E,e3,e8,e8,e8,e8,e8,A.V(e4,d,c)))
if(!(d6<d3.length))return A.a(d3,d6)
e3=d3[d6]
e4=e3&3
e3=B.c.T(e3,5)&3
e5=e.d
e5===$&&A.f()
e6=f.a(b5.h(0,e5>217&&A.ox(l,A.t(b5.h(0,f3)))!=null?"cellShadingRaw":"cellShading"))
e5=e6==null?e8:e6.h(0,d6)
d2.push(new A.br(d8,d7,e1-e0,e4>=2,e4===1,e3>=2,e3===1,e5,e2))}d7=A.ae(d2,!1,g)
d7.$flags=3
B.a.i(p,new A.aU(d7,d1,b2,b9,c3,c4,c5,c6,c7,c8,c1,c2,c9,d0))
B.a.W(n)
o=s.a
a9=b1}else{if(b5.h(0,"tableRevisionSnapshot")!=null||J.k(b5.h(0,"tableRevisionMarked"),!0))h.i(0,B.o)
B.a.i(m,b6)
if(b8){B.a.i(n,m)
m=A.h([],r)
if(n.length>63)throw A.b(B.i2)}}b2=l.aJ
b2===$&&A.f()
if(b2.q(0,b1))break}if(p.length===0||m.length!==0||n.length!==0)throw A.b(B.io)
t=A.D(A.rW(l,p),u.f)
s=b0==null
if(!J.k(s?e8:b0.h(0,"tableRtl"),!0))r=J.k(s?e8:b0.h(0,"tableRtl90"),!0)
else r=!0
l=J.k(s?e8:b0.h(0,f2),!0)
k=A.oY(s?B.q:b0)
A.u4(s?B.q:b0)
return new A.aF(t,l,r,k,q,b1)},
$S:92}
A.lL.prototype={
$1(a){var t=A.t(this.a.h(0,"tablePosition"+a))
return t==null?0:t},
$S:1}
A.lK.prototype={
$1(a){return J.k(this.a.$1(A.A(a)),0)},
$S:0}
A.b3.prototype={}
A.h9.prototype={}
A.jn.prototype={
eL(a){var t,s,r,q,p,o,n,m,l=a.a,k=l.length
if(k>4096||a.b.length+a.c.length>4096)throw A.b(B.hH)
for(t=this.a,s=0;s<k;++s){r=l[s]
q=r.a
if(t.v(q))throw A.b(B.ho)
t.j(0,q,r)}p=new A.jo(this)
for(l=a.b,k=l.length,t=this.b,s=0;s<k;++s){o=l[s]
if(o.at)continue
q=t.length
n=o.w!==0||o.x!==0||o.y!==0||o.z!==0
p.$1(new A.b3(o.b,q,o.e,o.as,!1,n,o.f,o.r))}for(l=a.c,k=l.length,s=0;s<k;++s){m=l[s]
if(m.cy||m.ay==null)continue
q=t.length
n=m.db!==0||m.dx!==0||m.dy!==0||m.fr!==0
p.$1(new A.b3(m.b,q,m.ay,m.cx,!0,n,m.f-m.d,m.r-m.e))}B.a.ac(t,new A.jp())},
e7(a){return a.d<=33554432-this.f&&a.a.length<=3145728-this.r},
hH(a,b){var t=this
if(!t.e7(a)||b>t.w)return!1
t.f=t.f+a.d
t.r=t.r+a.a.length
t.w-=b
return!0},
dv(a){var t,s,r,q=this.b,p=q.length
for(t=p,s=0;s<t;){r=B.c.D(s+t,2)
if(!(r<p))return A.a(q,r)
if(q[r].a<a)s=r+1
else t=r}return s},
hv(a){var t,s,r,q,p,o,n,m,l,k,j,i,h,g=this,f=null
if(a==null)return f
r=g.c
if(r.v(a))return r.h(0,a)
t=g.a.h(0,a)
r.j(0,a,f)
if(t==null||t.c.length>67108864-g.d||g.e>=8388608)return f
g.d=g.d+t.c.length
switch(t.b.a){case 0:case 1:q=t.c
if(q.length>2097152)return f
p=t.b===B.B?A.qZ(q):A.qY(q)
if(p==null)return f
o=p.a
n=p.b
m=t.b===B.B?"image/png":"image/jpeg"
break
case 4:case 5:s=null
try{s=A.oQ(t.c,!1,f,t.b,f,524288,f,f)}catch(l){if(A.a4(l) instanceof A.c)return f
else throw l}k=s.r
if(k==null||!s.f)return f
q=B.b_.b1(k)
if(q.length>2097152)return f
j=s.a
o=j.c-j.a
j=s.a
n=j.d-j.b
m="image/svg+xml"
break
default:return f}i="data:"+m+";base64,"
if(B.c.D(q.length+2,3)*4+i.length>8388608-g.e)return f
u.fn.k("aX.S").a(q)
h=i+B.aW.gbP().b1(q)
g.e=g.e+h.length
j=new A.h9(h,o,n,m==="image/svg+xml"?0:o*n)
r.j(0,a,j)
return j}}
A.jo.prototype={
$1(a){var t=a.a
if(t<0||t>2147483647)throw A.b(B.hB)
if(!a.d.a)B.a.i(this.a.b,a)},
$S:93}
A.jp.prototype={
$2(a,b){var t,s=u.ad
s.a(a)
s.a(b)
t=B.c.U(a.a,b.a)
return t!==0?t:B.c.U(a.b,b.b)},
$S:94}
A.ic.prototype={
hG(a){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e=this
u.eF.a(a)
if(a.length>20001)throw A.b(B.jy)
t=e.c
if(t.b.length===0){s=A.h([],u.s)
for(r=a.length,q=e.a,p=e.b,o=e.d,n=u.b,m=u.ln,l=0;l<a.length;a.length===r||(0,A.w)(a),++l){k=new A.eK(new A.a_(""),q,p,t,o,!1,0,A.m(n,m))
B.a.i(s,k.cO(a[l]))
j=e.e+k.x
e.e=j
if(j>67108864)throw A.b(B.b5)}return A.D(s,u.N)}i=A.h([],u.t)
for(r=a.length,q=e.a,p=e.b,o=e.d,n=u.b,m=u.ln,h=0,l=0;l<a.length;a.length===r||(0,A.w)(a),++l){g=new A.eK(new A.a_(""),q,p,t,o,!0,0,A.m(n,m))
g.cO(a[l])
B.a.i(i,g.x)
h+=g.x
if(h>67108864-e.e)throw A.b(B.b5)}t.w=67108864-e.e-h
s=A.h([],u.s)
for(f=0;f<a.length;++f){if(!(f<i.length))return A.a(i,f)
k=new A.eK(new A.a_(""),q,p,t,o,!1,25165824-i[f],A.m(n,m))
B.a.i(s,k.cO(a[f]))
e.e=e.e+k.x}return A.D(s,u.N)}}
A.eK.prototype={
cO(a){var t,s,r,q=this
u.Q.a(a)
q.fE(a)
t=q.c
s=t==null
if(!s)r=t<=0||t>65535
else r=!1
if(r)throw A.b(B.dB)
q.P('<div style="white-space:pre-wrap;overflow-wrap:anywhere;'+(s?"":"tab-size:"+B.j.u(t/20)+"pt;")+'">')
q.d0(a)
q.P("</div>")
t=q.a.a
return t.charCodeAt(0)==0?t:t},
d0(a){var t,s,r,q,p,o
u.Q.a(a)
for(t=J.am(a),s=u.b,r=0;r<t.gl(a);++r){q=t.h(a,r)
if(++this.y>2e5)A.d(B.A)
if(q instanceof A.aa){p=r>0&&t.h(a,r-1) instanceof A.aa?s.a(t.h(a,r-1)):null
o=r+1
this.fw(q,o<t.gl(a)&&t.h(a,o) instanceof A.aa?s.a(t.h(a,o)):null,p)
continue}if(q instanceof A.aF)this.h9(q)}},
fE(a){var t,s,r,q,p,o,n,m,l,k,j=this
u.Q.a(a)
t=j.b
if(t.length===0)return
s=A.nF(t).hI(a)
for(t=new A.a9(s,A.u(s).k("a9<1,2>")).gE(0),r=j.w,q=j.e;t.t();){p=t.d
p.toString
if(++j.y>2e5)A.d(B.A)
o=p.a
if(!q.eo(o.a))continue
n=p.b
if(n==null){r.j(0,o,B.pS)
continue}m=n.hA()
p=j.z
l=m==null
k=l?null:m.length
p+=k==null?0:k
j.z=p
if(p>4194304)throw A.b(B.fS)
r.j(0,o,new A.eJ(m,n.b,l,n.r))}},
fz(a4,a5,a6){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1=a4.d,a2=A.h([],u.s),a3=A.o6(a1.cy)
B.a.C(a2,a3.a)
t=a3.b
s=a5!=null&&a5.b===a4.a&&A.o5(a5.d,a1)
r=a6!=null&&a4.b===a6.a&&A.o5(a1,a6.d)
for(q=a1.cx,p=!1,o=0;o<4;++o){n=B.o2[o]
m=q.h(0,n)
if(n===B.W&&s){m=q.h(0,B.aE)
B.a.i(a2,"border-top:none")}if(n===B.X&&r){B.a.i(a2,"border-bottom:none")
continue}if(m==null)continue
l=m.c
k=!0
if(l<=255)k=m.e>31
if(k)throw A.b(B.iA)
j=m.a
A:{if("none"===j||"nil"===j){k="none"
break A}if("single"===j||"thick"===j){k="solid"
break A}if("double"===j){k="double"
break A}if("dotted"===j){k="dotted"
break A}if("dashed"===j||"dashSmallGap"===j||"dotDash"===j||"dotDotDash"===j){k="dashed"
break A}k=null
break A}if(k==null){p=!0
continue}if(m.f||m.r||B.pa.q(0,j))p=!0
i=m.d
h=n.b
if(i!=null){g=$.dX()
g=g.b.test(i)}else g=!1
g=g?"#"+i:"currentColor"
B.a.i(a2,"border-"+h+":"+A.E(l/8)+"pt "+k+" "+g)
if(k!=="none"&&m.e>0)B.a.i(a2,"padding-"+h+":"+m.e+"pt")}if(q.v(B.aE)?!0:p)t+=' data-word-border="approximate"'
f=a1.CW
q=J.am(f)
if(q.gl(f)>64)throw A.b(B.i9)
if(q.gai(f)){e=q.gY(f).a
d=e>0
for(c=-32769,b=0;b<q.gl(f);++b,c=a0){a=q.h(f,b)
a0=a.a
if(a0<-31680||a0>31680||a0<=c)throw A.b(B.hC)
d=d&&a0===e*(b+1)&&a.b===B.bW&&a.c===B.aI}if(d)B.a.i(a2,"tab-size:"+B.j.u(e/20)+"pt")
t+=d?' data-word-tabs="uniform-approximation"':' data-word-tabs="approximate"'}return new A.dJ(a2,t)},
fw(b3,b4,b5){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1=this,b2=null
u.b.a(b3)
b1.ds()
t=b3.d
s=t.d
r=s!=null
q=r&&s>=1&&s<=6?"h"+A.E(s):"p"
p=r&&s>=7&&s<=9?' role="heading" aria-level="'+A.E(s)+'"':""
r=b3.e
if((r==null?b2:r.c)===!0)p+=' data-word-formatting-revision="paragraph" title="Paragraph formatting changed"'
o=t.e
A:{if(B.L===o){r="left"
break A}if(B.az===o){r="center"
break A}if(B.aA===o){r="right"
break A}if(B.aB===o||B.U===o){r="justify"
break A}r=b2}r=A.h(["font-weight:normal","font-size:inherit","text-align:"+A.E(r),"margin-top:"+B.j.u(t.x/20)+"pt","margin-bottom:"+B.j.u(t.y/20)+"pt","margin-left:"+B.j.u(t.f/20)+"pt","margin-right:"+B.j.u(t.r/20)+"pt","text-indent:"+B.j.u(t.w/20)+"pt"],u.s)
if(o===B.U)r.push("text-align-last:justify")
if(t.as)r.push("break-after:avoid")
if(t.at)r.push("break-inside:avoid")
if(t.ax)r.push("break-before:page")
n=t.a
m=n.f
if(m)r.push("direction:rtl")
if(m)r.push("unicode-bidi:plaintext")
if(n.b)r.push("hyphens:none")
n=n.a
r.push("widows:"+(n?2:1))
r.push("orphans:"+(n?2:1))
l=b1.w.h(0,b3)
n=l==null
if((n?b2:l.b)==null)k=b2
else{m=l.b
m.toString
j=b3.r
k=A.uH(m,j==null?b2:j.a)}if((n?b2:l.c)!==!0)if(n){m=t.ay
m=m!=null&&m!==0&&b1.e.eo(b3.a)}else m=!1
else m=!0
if(m)p+=' data-word-numbering="unsupported"'
else if((n?b2:l.d)===!0)p+=' data-word-numbering="instance-approximation"'
i=b1.fz(b3,b5,b4)
B.a.C(r,i.a)
h=t.z
if(h!=null&&h!==0){m=t.Q&&h>0
j=Math.abs(h)
B.a.i(r,m?"line-height:"+A.E(j/240):"line-height:"+B.j.u(j/20)+"pt")}b1.P("<"+q+(p+i.b)+' style="'+B.a.aE(r,";")+'">')
r=b1.d
m=b3.a
j=b3.b
if(m<0||j<m||j>2147483647)A.d(B.fT)
g=B.a.aT(r.b,r.dv(m),r.dv(j))
if(!n){r=l.a
f=r!=null&&r.length!==0&&k!=null&&!k.x}else f=!1
if(f){e=l.b
switch(e.x.a){case 1:r="center"
break
case 2:r="right"
break
default:r="left"
break}b1.P('<span data-word-list-label="true" style="text-indent:0;text-align:'+r+';">')
r=l.a
r.toString
b1.h_(new A.c9(m,m,r,b2,k,!1,!1,b2,b2,b2))
b1.P("</span>")
switch(e.f.a){case 0:b1.P("\t")
break
case 1:b1.P(" ")
break
case 2:break}}for(r=b3.c,n=r.length,d=0,c=0;c<n;++c){b=r[c]
if(++b1.y>2e5)A.d(B.A)
m=b.a
for(;;){j=g.length
if(d<j){if(!(d>=0))return A.a(g,d)
a=g[d].a<m}else a=!1
if(!a)break
a0=d+1
if(!(d>=0&&d<j))return A.a(g,d)
A.mu(b1,g[d])
d=a0
f=!0}if(b.e.x){m=b.b
for(;;){if(d<j){if(!(d>=0))return A.a(g,d)
a=g[d].a<m}else a=!1
if(!a)break;++d}continue}j=b.b
a=b.c
a1=a.length
a2=a1===j-m
a3=!0
a4=0
for(;;){a5=g.length
if(d<a5){if(!(d>=0))return A.a(g,d)
a6=g[d].a<j}else a6=!1
if(!a6)break
a0=d+1
if(!(d>=0&&d<a5))return A.a(g,d)
a7=g[d]
a8=a7.a-m
a5=!0
if(a8>=a4)if(a8<=a1)if(a2)if(a8>0)if(a8<a1){a5=a8-1
a5=a.charCodeAt(a5)>=55296&&a.charCodeAt(a5)<=56319}else a5=!1
else a5=!1
if(a5)throw A.b(B.fC)
if(a8>a4)b1.cp(b,B.e.ak(a,a4,a8))
A.mu(b1,a7)
a4=a8
d=a0
f=a3}if(a4<a1){b1.cp(b,B.e.bA(a,a4))
f=a3}}for(;r=g.length,d<r;d=a0,f=!0){a0=d+1
if(!(d>=0))return A.a(g,d)
A.mu(b1,g[d])}a9=b3.r
r=!1
if(a9!=null)if(!a9.a.x)r=a9.b||a9.c
if(r){r=a9.c
b0=r?"deleted":"inserted"
r=r?"background-color:#ffe8e8;text-decoration:line-through":"background-color:#e5f5e5;text-decoration:underline"
b1.P('<span data-word-paragraph-mark="'+b0+'" title="Paragraph mark '+b0+'" style="'+r+';">\xb6</span>')
f=!0}if(!f)b1.P("<br>")
b1.P("</"+q+">")},
cp(b1,b2){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3=this,a4=null,a5="</span>",a6=b1.e,a7=b1.d,a8=a7==null,a9=a8?a4:a7.gea(),b0=!a8
if(b0){t=b1.c
if(t.length!==0){t=new A.c_(t)
t=t.J(t,new A.jq())}else t=!0}else t=!1
if(t)throw A.b(B.iM)
s=a6.as
if(s<0||s>3276)throw A.b(B.iX)
r=s>0&&a6.Q==null
t=A.h([],u.s)
if(r)t.push("font-kerning:auto")
else{if(s!==0){q=a6.Q
q.toString
q=q<s}else q=!0
t.push("font-kerning:"+(q?"none":"normal"))}if(a6.a)t.push("font-weight:bold")
if(a6.b)t.push("font-style:italic")
if(a6.r)t.push("font-variant:small-caps")
if(a6.w)t.push("text-transform:uppercase")
if(a6.e||a6.f)t.push("text-decoration:line-through")
if(a6.f)t.push("text-decoration-style:double")
p=a6.Q
if(p!=null){q=p>0
o=p}else{o=a4
q=!1}if(q){if(typeof o!=="number")return o.hU()
t.push("font-size:"+A.E(o/2)+"pt")}n=a6.at
q=!1
if(n!=null){m=$.dX()
q=m.b.test(n)
l=n}else l=a4
if(q)t.push("color:#"+A.E(l))
k=a6.ax
q=!1
if(k!=null){m=$.dX()
q=m.b.test(k)
l=k}else l=a4
if(q)t.push("background-color:#"+A.E(l))
j=a6.CW
if(j!=null)t.push("letter-spacing:"+B.j.u(j/20)+"pt")
q=a6.ay
if(q===B.cj)t.push("vertical-align:super")
if(q===B.ck)t.push("vertical-align:sub")
i=a6.ch
if(i!=null){q=i!==0
h=i}else{h=a4
q=!1}if(q){if(typeof h!=="number")return h.aN()
t.push("position:relative;top:"+A.E(-h/2)+"pt")}g=a8?a4:a7.a
if(g==null)g=a6.y
if(g!=null){a8=g.length
a8=a8!==0&&a8<=256}else a8=!1
if(a8){a8=u.cr
B.a.i(t,"font-family:'"+A.nH(new A.dG(g),a8.k("p(l.E)").a(new A.jr()),a8.k("l.E"),u.N).ba(0)+"'")}a8=b1.Q
q=a8==null
if((q?a4:a8.c)===!0)a3.P('<span data-word-formatting-revision="character" title="Character formatting changed" style="outline:1px dotted #805a00;">')
m=b1.r
if(m)a3.P('<del style="background-color:#ffe8e8;text-decoration:line-through;">')
f=b1.f
if(f)a3.P('<ins style="background-color:#e5f5e5;text-decoration:underline;">')
if(t.length!==0){e=a9==null?"":' data-word-symbol="'+a9+'"'
d=r?' data-word-kerning="threshold-unresolved" data-word-kerning-threshold-half-points="'+s+'"':""
a3.P("<span"+e+d+' style="'+B.a.aE(t,";")+'">')}e=a6.c
if(e){c=a6.d
A:{if("double"===c){d="double"
break A}if("dotted"===c||"dottedHeavy"===c){d="dotted"
break A}if("dash"===c||"dotDash"===c||"dotDotDash"===c||"dashedHeavy"===c||"dashDotHeavy"===c||"dashDotDotHeavy"===c||"dashLong"===c||"dashLongHeavy"===c){d="dashed"
break A}if("wave"===c||"wavyHeavy"===c||"wavyDouble"===c){d="wavy"
break A}d="solid"
break A}b=B.ph.q(0,c)
a=!B.pg.q(0,c)?' data-word-underline="approximate"':""
a0=b?"text-decoration-thickness:0.12em;":""
a3.P("<span"+a+' style="text-decoration:underline;text-decoration-style:'+d+";"+a0+'">')}a1=b2==null?b1.c:b2
if(b0){a2=a7.b
b0=!1
if(a2>=32)if(a2<65534)b0=a2<55296||a2>57343
if(b0)a1=B.e.ab(A.L(a2),a1.length)}a3.hb(a1)
if(e)a3.P(a5)
if(t.length!==0)a3.P(a5)
if(f)a3.P("</ins>")
if(m)a3.P("</del>")
if((q?a4:a8.c)===!0)a3.P(a5)},
h_(a){return this.cp(a,null)},
h9(c4){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8,b9,c0,c1,c2,c3=this
u.it.a(c4)
if(++c3.Q>63)throw A.b(B.J)
t=A.h([],u.mR)
s=u.k
r=u.a5
q=A.m(s,r)
for(p=c4.c,o=p.length,n=u.Y,m=u.fZ,l=u.S,k=u.gi,j=0;j<o;++j,q=g){i=p[j]
if(++c3.y>2e5)A.d(B.A)
h=A.h([],k)
g=A.m(s,r)
for(f=i.a,e=f.length,d=i.b,c=0;c<e;c=b){if(++c3.y>2e5)A.d(B.A)
b=c+1
if(!(c>=0))return A.a(f,c)
a=f[c]
a0=A.h([a],m)
if(a.d&&!a.e)for(;;){if(b<e){if(!(b>=0))return A.a(f,b)
a1=f[b]
a1=a1.e&&!a1.d}else a1=!1
if(!a1)break
if(++c3.y>2e5)A.d(B.A)
a2=b+1
if(!(b>=0&&b<e))return A.a(f,b)
B.a.i(a0,f[b])
b=a2}a3=b-c
a4=A.h([],n)
for(a1=a0.length,a5=0;a5<a0.length;a0.length===a1||(0,A.w)(a0),++a5){a6=a0[a5].b
a7=a6.length
a8=0
for(;a8<a7;++a8){a9=a6[a8]
if(++c3.y>2e5)A.d(B.A)
B.a.i(a4,a9)}}b0=B.a.ae(a0,new A.jv())
b1=new A.v(c,a3)
b2=q.h(0,b1)
if(b0&&b2!=null){++b2.r
B.a.C(b2.b,a4)
g.j(0,b1,b2)
continue}a1=B.a.ae(a0,new A.jw())?B.a.bs(a0,0,new A.jx(),l):null
a6=a.w
b3=new A.dI(a,a4,d,a3,a1,a6==null?a.x.a:a6)
B.a.i(h,b3)
if(B.a.ae(a0,new A.jy()))g.j(0,b1,b3)}B.a.i(t,h)}s=o===0
if(s)b4=0
else{r=A.N(p)
b4=new A.X(p,r.k("e(1)").a(new A.jz()),r.k("X<1,e>")).ef(0,new A.jA())}if(b4<-31680||b4>31680)throw A.b(B.hi)
if(!s&&B.a.ae(p,new A.jB())){s=A.N(p)
b5=new A.X(p,s.k("e(1)").a(new A.jC()),s.k("X<1,e>")).ef(0,new A.jD())-b4}else b5=null
switch(c4.f.a){case 0:s="margin-inline-start:"+B.j.u(b4/20)+"pt;"
break
case 1:s="margin-inline-start:auto;margin-inline-end:auto;"
break
case 2:s="margin-inline-start:auto;margin-inline-end:0;"
break
default:s=A.d(B.fK)}b6=B.a.J(p,new A.jE(b4))
r=c4.e
n=r?' dir="rtl"':""
m=b6?' data-word-table-grid="approximate"':""
l=c4.d?"auto":"fixed"
k=b5==null?"":"width:"+B.j.u(b5/20)+"pt;"
c3.P("<table"+n+m+' style="border-collapse:collapse;table-layout:'+l+";"+s+k+'"><tbody>')
for(b7=0;b7<t.length;++b7){i=t[b7]
if(!(b7<o))return A.a(p,b7)
b8=p[b7]
b9=b8.x
s=b9!=null
if(s)n=b9<-31680||b9>31680
else n=!1
if(n)throw A.b(B.j0)
n=s&&b9<0?' data-word-row-height="approximate-exact"':""
m=b8.y===!0?"break-inside:avoid;":""
s=!s||b9===0?"":"height:"+B.j.u(Math.abs(b9)/20)+"pt;"
c3.P("<tr"+n+' style="'+m+s+'">')
for(s=i.length,j=0;j<i.length;i.length===s||(0,A.w)(i),++j){b3=i[j]
n=b3.c
c0=n?"th":"td"
b5=b3.e
c1=A.o6(b3.f)
c2=c3.ha(b3.a,r)
n=n?' scope="col"':""
m=b3.d
m=m>1?' colspan="'+m+'"':""
l=b3.r
l=l>1?' rowspan="'+l+'"':""
k=B.a.aE(c2.a,";")
f=c1.a
f=f.length===0?"":B.a.aE(f,";")+";"
e=b5!=null&&b5>0?"width:"+B.j.u(b5/20)+"pt;":""
c3.P("<"+c0+n+m+l+c1.b+c2.b+' style="'+k+";"+f+e+'">')
c3.d0(b3.b)
c3.P("</"+c0+">")}c3.P("</tr>")}c3.P("</tbody></table>");--c3.Q},
ha(a,b){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e=a.x,d=e.c
if(d==null)d=B.bx
t=A.h(["vertical-align:"+(d===B.by?"middle":d.b)],u.s)
if(e.gcJ()!=null){s=e.gcJ()
s.toString
t.push("white-space:"+(s?"pre":"pre-wrap"))}if(e.gcJ()===!0)t.push("overflow-wrap:normal")
r=new A.js(b)
for(s=e.b.gaO(),s=s.gE(s),q=!1;s.t();){p=s.gA()
o=p.a
n=p.b
if(o.a>=4){p=n.a
if(p!=="none"&&p!=="nil")q=!0
continue}p=n.c
if(p>255)throw A.b(B.h_)
m=n.a
A:{if("none"===m||"nil"===m){l="none"
break A}if("single"===m||"thick"===m){l="solid"
break A}if("double"===m){l="double"
break A}if("dotted"===m){l="dotted"
break A}if("dashed"===m||"dashSmallGap"===m||"dotDash"===m||"dotDotDash"===m){l="dashed"
break A}l=null
break A}if(l==null)q=!0
else{k=A.E(r.$1(o.b))
j=n.d
if(j!=null){i=$.dX()
i=i.b.test(j)}else i=!1
j=i?"#"+j:"currentColor"
B.a.i(t,"border-"+k+":"+A.E(p/8)+"pt "+l+" "+j)}if(n.f||n.r||B.pk.q(0,m))q=!0}for(s=e.x.gaO(),s=s.gE(s);s.t();){p=s.gA()
l=p.a
if(l.a>=4)continue
h=p.b
if(h==null)h=0
if(h<0||h>31680)throw A.b(B.jx)
B.a.i(t,"padding-"+A.E(r.$1(l.b))+":"+B.j.u(h/20)+"pt")}g=e.f
f=q?' data-word-border="approximate"':""
if(g!=null&&g!==B.bz)f+=' data-word-cell-text-direction="'+g.b+'"'
if(e.r===!0)f+=' data-word-cell-fit-text="approximate"'
return new A.dJ(t,e.w===!0?f+' data-word-cell-hide-mark="approximate"':f)},
hb(a){var t,s,r,q,p,o,n
for(t=a.length,s=0;s<t;s=r){r=s+4096
if(r>t)r=t
if(r<t){q=r-1
if(!(q>=0))return A.a(a,q)
p=a.charCodeAt(q)
if(p>=55296&&p<=56319)r=q}o=B.e.ak(a,s,r)
n=B.kh.c4(o,0,o.length)
o=n==null?o:n
q=A.co(o,"\n","<br>")
q=A.co(q,"\f",'<br style="break-after:page;">')
this.P(A.co(q,"\x0e",'<br style="break-after:column;">'))}},
ds(){if(++this.y>2e5)throw A.b(B.A)},
P(a){var t=this,s=t.x
if(a.length>25165824-s)throw A.b(B.bj)
s+=B.b_.b1(a).length
t.x=s
if(s>25165824)throw A.b(B.bj)
if(!t.f)t.a.a+=a}}
A.jq.prototype={
$1(a){return a!==65532},
$S:0}
A.jr.prototype={
$1(a){return"\\"+B.c.aX(A.A(a),16)+" "},
$S:6}
A.jv.prototype={
$1(a){u.r.a(a)
return a.r&&!a.f},
$S:10}
A.jw.prototype={
$1(a){u.r.a(a)
return!0},
$S:10}
A.jx.prototype={
$2(a,b){return A.A(a)+u.r.a(b).c},
$S:30}
A.jy.prototype={
$1(a){u.r.a(a)
return a.f&&!a.r},
$S:10}
A.jz.prototype={
$1(a){return u.f.a(a).e},
$S:31}
A.jA.prototype={
$2(a,b){A.A(a)
A.A(b)
return a<b?a:b},
$S:2}
A.jB.prototype={
$1(a){return B.a.ae(u.f.a(a).a,new A.ju())},
$S:16}
A.ju.prototype={
$1(a){u.r.a(a)
return a.c>0},
$S:10}
A.jC.prototype={
$1(a){u.f.a(a)
return a.e+B.a.bs(a.a,0,new A.jt(),u.S)},
$S:31}
A.jt.prototype={
$2(a,b){return A.A(a)+u.r.a(b).c},
$S:30}
A.jD.prototype={
$2(a,b){A.A(a)
A.A(b)
return a>b?a:b},
$S:2}
A.jE.prototype={
$1(a){return u.f.a(a).e!==this.a},
$S:16}
A.js.prototype={
$1(a){var t
if(!this.a)t=a
else if(a==="left")t="right"
else t=a==="right"?"left":a
return t},
$S:98}
A.dI.prototype={}
A.eJ.prototype={}
A.dJ.prototype={}
A.j_.prototype={
eJ(a1,a2,a3,a4,a5,a6){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0=this
B.a.C(a0.a,a3)
for(t=a6.length,s=a0.b,r=a0.c,q=a0.r,p=0;p<a6.length;a6.length===t||(0,A.w)(a6),++p){o=a6[p]
n=o.a
if(s.v(n))a0.x=!0
s.j(0,n,o)
B.a.i(r,o)
if(o.b===B.aH&&A.qJ(o))q.i(0,n)}B.a.ac(r,new A.j2())
for(t=r.length,m=-1,p=0;p<t;++p){o=r[p]
s=o.c
if(s<m||o.d<s)a0.x=!0
m=o.d}for(t=a4.c,s=t.length,r=a0.d,n=a0.e,l=a0.f,p=0;p<s;++p){k=t[p]
j=k.c
i=k.a
h=new A.az(j,i,k.b)
if(r.v(h))a0.x=!0
r.j(0,h,k)
n.en(new A.v(j,i),new A.j3(),new A.j4())
i=k.ch
g=B.c.T(i==null?0:i,16)
if(g>0)l.en(new A.v(j,g),new A.j5(),new A.j6())}r=u.n
n=A.h([],r)
for(l=a3.length,p=0;p<a3.length;a3.length===l||(0,A.w)(a3),++p){f=a3[p]
n.push(new A.v(f.c,f.d))}for(l=a1.length,p=0;p<a1.length;a1.length===l||(0,A.w)(a1),++p){e=a1[p]
n.push(new A.v(e.b,e.c))}for(l=a5.length,p=0;p<a5.length;a5.length===l||(0,A.w)(a5),++p){j=a5[p].b
n.push(new A.v(j,j))}for(l=a2.length,p=0;p<a2.length;a2.length===l||(0,A.w)(a2),++p){d=a2[p]
j=d.b
j=A.h([new A.v(j,j)],r)
i=d.d
if(i!=null&&d.e!=null){c=d.e
c.toString
j.push(new A.v(i,c))}B.a.C(n,j)}for(r=a4.b,l=r.length,p=0;p<l;++p){j=r[p].b
n.push(new A.v(j,j))}for(r=a4.d,l=r.length,p=0;p<l;++p){j=r[p].b
n.push(new A.v(j,j))}for(p=0;p<s;++p){r=t[p].b
n.push(new A.v(r,r))}B.a.ac(n,new A.j7())
for(t=n.length,s=a0.w,p=0;p<n.length;n.length===t||(0,A.w)(n),++p){b=n[p]
r=b.b
l=b.a
if(r<l)a0.x=!0
if(s.length!==0&&l<=B.a.gK(s).b){if(0>=s.length)return A.a(s,-1)
a=s.pop()
l=a.b
if(l>r)r=l
B.a.i(s,new A.v(a.a,r))}else B.a.i(s,b)}for(t=a3.length,p=0;p<a3.length;a3.length===t||(0,A.w)(a3),++p)q.Z(0,a3[p].b)},
hJ(a6,a7){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b,a,a0,a1,a2,a3,a4=this,a5=null
u.bN.a(a7)
t=a4.b.h(0,a6.b)
s=!0
if(!a4.x)if(a6.c){s=a6.a
s=s<1||s>65535||a6.r!==1||a6.x!=null||a4.f.h(0,new A.v(!0,s))!==2||J.an(a7)!==2||t==null||!a4.r.q(0,t.a)||a4.fj(t.c,t.d)}if(s)return a5
s=J.am(a7)
r=s.h(a7,0)
q=s.h(a7,1)
p=r.b
o=q.b
if(p===o)return a5
n=r.a
m=a6.e
l=n===m&&p===a6.d?r:q
k=l===r?q:r
if(l.a!==m||l.b!==a6.d)return a5
for(s=s.gE(a7),m=a4.d,j=a6.a<<16>>>0,i=q.a,h=n===i,g=a4.e;s.t();){f=s.gA()
e=f.a
d=f.b
c=m.h(0,new A.az(!0,e,d))
b=c==null
a=b?a5:c.fx
a0=!0
if(f.c===0){f=f.d
if((f==null?0:f)===0)if(!b)if(c.b===d)if(c.ch===j){f=c.CW
if((f==null?0:f)===0)if(!c.cy){f=c.cx
if(!f.a)if(!f.b)if(!f.c)if(f.f==null)if(f.r==null){f=g.h(0,new A.v(!0,e))
f=f!==(h?2:1)||a==null||a.a!==202||(a.b&63)!==0}else f=a0
else f=a0
else f=a0
else f=a0
else f=a0}else f=a0
else f=a0}else f=a0
else f=a0
else f=a0
else f=a0}else f=a0
if(f)return a5}if(h){s=m.h(0,new A.az(!0,n,p))
s.toString
a1=m.h(0,new A.az(!0,i,o))
if(s.fx!=a1.fx||s.ax!=a1.ax||s.ay!=null||a1.ay!=null)return a5}a2=a4.cj(l.b)
a3=a4.cj(k.b)
s=!0
if(a2!=null)if(a3!=null)if(a2.a!==a3.a)if(a2.b===B.M)if(a3.b===B.M){s=a2.w
s=s==null||s<0||s!==a3.w||A.mk([a2.x,a3.x],u.nQ).a!==2||!B.a.ae(A.h([a2,a3],u.l),new A.j8())}if(s)return a5
return new A.iZ(l,k)},
hP(a,a0){var t,s,r,q,p,o,n,m,l,k,j,i,h,g,f,e,d,c,b=this
u.bN.a(a0)
t=b.b.h(0,a.b)
s=!0
if(!b.x)if(t!=null)if(a.c)if(a.r===1){s=J.am(a0)
s=s.gl(a0)<2||s.gl(a0)>4096}if(s)return!1
r=A.z(u.N)
for(s=J.at(a0),q=a.e,p=b.d,o=u.ch,n=a.a<<16>>>0,m=b.e,l=a.d,k=0;s.t();){j=s.gA()
i=j.a
h=j.b
g=p.h(0,new A.az(!0,i,h))
f=b.cj(h)
e=g==null
d=e?null:g.fx
c=!0
if(!e)if(f!=null)if(A.mk([B.M,B.aG],o).q(0,f.b))if(r.i(0,f.a))if(j.c===0){j=j.d
if((j==null?0:j)===0)if(g.ch===n){j=g.CW
if((j==null?0:j)===0)if(m.h(0,new A.v(!0,i))===1)if(!g.cy){j=g.cx
j=j.a||j.b||j.c||j.f!=null||j.r!=null||d==null||d.a!==202||(d.b&63)!==0}else j=c
else j=c
else j=c}else j=c
else j=c}else j=c
else j=c
else j=c
else j=c
else j=c
if(j)return!1
if(i===q&&h===l)++k}if(k!==1)return!1
s=A.ch("[\\x13-\\x15]",!0)
q=t.f
if(s.b.test(q)&&!B.a.J(b.a,new A.j9(t)))return!1
return new A.ja().$2(t.e,0)},
cj(a){var t,s,r,q,p=this.c,o=p.length
for(t=o,s=0;s<t;){r=B.c.D(s+t,2)
if(!(r<o))return A.a(p,r)
q=p[r]
if(a<q.c)t=r
else if(a>=q.d)s=r+1
else return q}return null},
fj(a,b){var t,s,r,q,p=this.w,o=p.length
for(t=o,s=0;s<t;){r=B.c.D(s+t,2)
if(!(r<o))return A.a(p,r)
q=p[r]
if(b<q.a)t=r
else if(a>q.b)s=r+1
else return!0}return!1}}
A.j2.prototype={
$2(a,b){var t=u.C
return B.c.U(t.a(a).c,t.a(b).c)},
$S:15}
A.j3.prototype={
$1(a){return A.A(a)+1},
$S:1}
A.j4.prototype={
$0(){return 1},
$S:8}
A.j5.prototype={
$1(a){return A.A(a)+1},
$S:1}
A.j6.prototype={
$0(){return 1},
$S:8}
A.j7.prototype={
$2(a,b){var t=u.k
return B.c.U(t.a(a).a,t.a(b).a)},
$S:14}
A.j8.prototype={
$1(a){var t=u.C.a(a).x
return t===B.bC||t===B.bD},
$S:5}
A.ja.prototype={
$2(a,b){var t,s,r,q,p,o,n,m,l,k,j,i,h,g=null
u.Q.a(a)
if(b>63)return!1
for(t=a.length,s=b+1,r=0;r<t;++r){q=a[r]
if(q instanceof A.aF)for(p=q.c,o=p.length,n=0;n<o;++n){m=p[n]
if(m.d!=null)return!1
for(l=m.a,k=l.length,j=0;j<k;++j){i=l[j]
if(!this.$2(i.b,s))return!1}}else if(q instanceof A.aa){p=!0
if(q.f==null)if(q.e==null){o=q.r
l=o==null
k=l?g:o.b
if(k!==!0){k=l?g:o.c
if(k!==!0)if((l?g:o.d)==null)if((l?g:o.e)==null)p=(l?g:o.f)!=null}}if(p)return!1
for(p=q.c,o=p.length,n=0;n<o;++n){h=p[n]
if(h.f||h.r||h.y!=null||h.z!=null||h.Q!=null)return!1}}}return!0},
$S:99}
A.j9.prototype={
$1(a){return u.V.a(a).b===this.a.a},
$S:9}
A.j1.prototype={
$1(a){var t,s,r,q,p=null
u.m.a(a)
t=!1
if(a instanceof A.aa)if(a.d.ay==null)if(a.f==null)if(a.e==null){s=a.r
r=s==null
q=r?p:s.b
if(q!==!0){q=r?p:s.c
if(q!==!0)if((r?p:s.d)==null)if((r?p:s.e)==null)t=(r?p:s.f)==null&&B.a.ae(a.c,new A.j0())}}return t},
$S:100}
A.j0.prototype={
$1(a){u.ek.a(a)
return!a.f&&!a.r&&a.y==null&&a.z==null&&a.Q==null},
$S:101}
A.iZ.prototype={};(function aliases(){var t=J.c2.prototype
t.ew=t.u
t=A.J.prototype
t.ex=t.aC
t=A.cP.prototype
t.ez=t.au
t.eA=t.bx
t.eB=t.cU
t.ey=t.cS})();(function installTearOffs(){var t=hunkHelpers._static_2,s=hunkHelpers._instance_1u,r=hunkHelpers._static_1,q=hunkHelpers.installStaticTearOff
t(J,"tw","qj",11)
s(A.aT.prototype,"gho","v",35)
t(A,"ug","qp",11)
t(A,"uh","tl",11)
r(A,"ul","th",21)
t(A,"p4","q8",103)
r(A,"p5","qW",1)
t(A,"ue","mJ",75)
s(A.hd.prototype,"gdC","H",73)
q(A,"mV",1,null,["$2","$1"],["oJ",function(a){return A.oJ(a,null)}],69,0)})();(function inheritance(){var t=hunkHelpers.mixin,s=hunkHelpers.inherit,r=hunkHelpers.inheritMany
s(A.G,null)
r(A.G,[A.mf,J.fn,A.ew,J.cr,A.b1,A.Y,A.J,A.iV,A.l,A.aH,A.en,A.cU,A.e3,A.bQ,A.e6,A.aS,A.bx,A.aI,A.dD,A.dn,A.bS,A.b_,A.iW,A.iS,A.bZ,A.S,A.iL,A.cM,A.cN,A.cL,A.ea,A.eN,A.fX,A.fS,A.hi,A.fZ,A.kj,A.bc,A.h8,A.hk,A.d4,A.hc,A.bT,A.f1,A.hl,A.bW,A.be,A.bA,A.fd,A.aX,A.jc,A.fi,A.jI,A.kk,A.a7,A.c0,A.h3,A.fK,A.ez,A.jm,A.c,A.fm,A.ar,A.es,A.fO,A.a_,A.hY,A.jb,A.hX,A.b2,A.jF,A.k2,A.i_,A.fl,A.eu,A.hw,A.fH,A.cs,A.dm,A.aR,A.hE,A.hK,A.U,A.hL,A.d_,A.cW,A.cB,A.fv,A.d5,A.hn,A.kE,A.kD,A.cc,A.fB,A.ig,A.ei,A.iF,A.c7,A.bm,A.bn,A.ie,A.cE,A.ej,A.ee,A.cI,A.dz,A.fw,A.ef,A.em,A.bG,A.a8,A.fy,A.hW,A.bV,A.he,A.cY,A.dK,A.dQ,A.cZ,A.cX,A.eO,A.ci,A.hd,A.iv,A.ih,A.fD,A.dw,A.h_,A.bt,A.dx,A.b9,A.eh,A.fA,A.ix,A.iy,A.iz,A.mi,A.iA,A.ek,A.id,A.ib,A.eg,A.aZ,A.dv,A.du,A.i8,A.ce,A.aM,A.cy,A.fx,A.c6,A.ia,A.aY,A.bF,A.ao,A.aU,A.iI,A.fF,A.br,A.bq,A.bk,A.cJ,A.fE,A.c9,A.fu,A.iB,A.iu,A.iC,A.el,A.cA,A.fC,A.dy,A.iE,A.iH,A.iJ,A.aw,A.fG,A.ca,A.M,A.hf,A.jg,A.h6,A.eH,A.h7,A.d3,A.bz,A.bU,A.ks,A.bR,A.h2,A.eR,A.jP,A.jR,A.h1,A.h0,A.jk,A.ag,A.bX,A.k0,A.k3,A.d0,A.k_,A.hj,A.dN,A.bB,A.hg,A.b3,A.h9,A.jn,A.ic,A.eK,A.dI,A.eJ,A.dJ,A.j_,A.iZ])
r(J.fn,[J.e7,J.e9,J.eb,J.dr,J.ds,J.dq,J.c1])
r(J.eb,[J.c2,J.n,A.cO,A.ep])
r(J.c2,[J.fL,J.cT,J.bD])
s(J.fo,A.ew)
s(J.i2,J.n)
r(J.dq,[J.e8,J.fp])
r(A.Y,[A.dt,A.eA,A.fq,A.fV,A.fP,A.h4,A.ed,A.f7,A.bh,A.eD,A.fU,A.cR,A.fc])
s(A.dH,A.J)
s(A.c_,A.dH)
r(A.l,[A.C,A.bK,A.a3,A.eE,A.e5,A.eL,A.fW,A.hh,A.ck,A.dG])
r(A.C,[A.W,A.cu,A.I,A.ba,A.a9])
r(A.W,[A.cS,A.X,A.cQ,A.hb,A.eI])
s(A.e2,A.bK)
s(A.e1,A.e5)
r(A.aI,[A.d2,A.dL,A.cj])
r(A.d2,[A.v,A.eS])
s(A.az,A.dL)
r(A.cj,[A.by,A.dM,A.eT])
s(A.dP,A.dD)
s(A.eB,A.dP)
s(A.e0,A.eB)
r(A.dn,[A.ac,A.aB])
r(A.b_,[A.dp,A.eU,A.f2])
r(A.dp,[A.aL,A.F])
s(A.et,A.eA)
r(A.bZ,[A.fa,A.fb,A.fT,A.lT,A.lV,A.iO,A.jf,A.hC,A.hD,A.hA,A.hB,A.hz,A.hx,A.hJ,A.hF,A.hH,A.hG,A.hR,A.hN,A.hP,A.hQ,A.i9,A.lF,A.lO,A.lx,A.ly,A.m5,A.m4,A.lv,A.lD,A.jL,A.jK,A.jM,A.jO,A.m0,A.m1,A.m2,A.m3,A.m_,A.il,A.im,A.io,A.iD,A.m6,A.iG,A.ji,A.km,A.kp,A.ko,A.lo,A.lG,A.lH,A.lI,A.kr,A.kA,A.ku,A.kv,A.kw,A.kt,A.kx,A.ky,A.kz,A.jU,A.jV,A.jW,A.jX,A.jY,A.jZ,A.jS,A.jT,A.lB,A.kG,A.kH,A.lw,A.lt,A.ll,A.lm,A.kK,A.kI,A.kJ,A.l1,A.l_,A.l0,A.l2,A.kM,A.kZ,A.kS,A.kT,A.kU,A.kV,A.kW,A.kX,A.kY,A.kO,A.kP,A.kQ,A.kf,A.k9,A.kc,A.k8,A.k5,A.lp,A.lJ,A.l6,A.l7,A.l5,A.l8,A.lg,A.lh,A.lc,A.lb,A.li,A.lj,A.lL,A.lK,A.jo,A.jq,A.jr,A.jv,A.jw,A.jy,A.jz,A.jB,A.ju,A.jC,A.jE,A.js,A.j3,A.j5,A.j8,A.j9,A.j1,A.j0])
r(A.fT,[A.fR,A.dk])
r(A.S,[A.aT,A.ha])
r(A.fb,[A.i3,A.lU,A.iM,A.iQ,A.jJ,A.je,A.hy,A.hT,A.hS,A.hU,A.hM,A.lN,A.lX,A.jN,A.iw,A.it,A.ip,A.jh,A.jj,A.lr,A.kn,A.kC,A.kN,A.kR,A.l4,A.ke,A.kg,A.kb,A.k4,A.l9,A.ld,A.lf,A.jp,A.jx,A.jA,A.jt,A.jD,A.j2,A.j7,A.ja])
r(A.aT,[A.ec,A.cx])
r(A.ep,[A.eo,A.bb])
s(A.eP,A.bb)
s(A.eQ,A.eP)
s(A.bu,A.eQ)
r(A.bu,[A.fI,A.eq,A.fJ,A.bL])
s(A.dO,A.h4)
s(A.bd,A.eU)
s(A.eC,A.f2)
s(A.aA,A.bW)
s(A.eV,A.bA)
s(A.eW,A.be)
s(A.eX,A.eW)
s(A.ey,A.eX)
r(A.fd,[A.kh,A.hv,A.fh,A.i5,A.i4,A.iY])
r(A.aX,[A.dZ,A.ff,A.fr])
s(A.fs,A.ed)
s(A.jH,A.jI)
s(A.ft,A.ff)
s(A.i7,A.kh)
r(A.fa,[A.hV,A.hO,A.lE,A.lz,A.ii,A.ij,A.ik,A.is,A.iq,A.ir,A.kq,A.kB,A.kF,A.kL,A.kd,A.ka,A.k6,A.k7,A.lq,A.la,A.le,A.j4,A.j6])
r(A.bh,[A.bM,A.fj])
s(A.lk,A.jb)
r(A.h3,[A.cV,A.dl,A.ct,A.x,A.bl,A.b7,A.cd,A.bs,A.av,A.c8,A.cF,A.c5,A.cH,A.b8,A.c3,A.Q,A.bE,A.dB,A.bH,A.aq,A.cD,A.cG,A.a2,A.bo,A.bp,A.ap,A.ad,A.aG,A.cz,A.cK,A.c4,A.cb,A.O,A.Z])
s(A.fk,A.fl)
s(A.cP,A.eu)
r(A.c,[A.fz,A.cC,A.dA])
s(A.h5,A.cP)
r(A.ao,[A.aa,A.aF])
t(A.dH,A.bx)
t(A.eP,A.J)
t(A.eQ,A.aS)
t(A.eW,A.l)
t(A.eX,A.b_)
t(A.dP,A.f1)
t(A.f2,A.hl)})()
var v={G:typeof self!="undefined"?self:globalThis,typeUniverse:{eC:new Map(),tR:{},eT:{},tPV:{},sEA:[]},mangledGlobalNames:{e:"int",T:"double",aD:"num",p:"String",o:"bool",es:"Null",r:"List",G:"Object",H:"Map",aE:"JSObject"},mangledNames:{},types:["o(e)","e(e)","e(e,e)","o(aM)","o(p)","o(aZ)","p(e)","~()","e()","o(c6)","o(br)","e(@,@)","o(aR)","~(r<ao>,e)","e(+(e,e),+(e,e))","e(aZ,aZ)","o(aU)","p?(cA)","~(G?,G?)","e(e,e,e)","o(o)","@(@)","~(e)","H<p,G?>(e)","o(cy)","~(b0,cW)","e(Q,Q)","r<ag>()","bz(e)","~(e,e)","e(e,br)","e(aU)","~(e?,e,e,p)","o(a2,o,o)","o(a2)","o(G?)","dw()","+(e,e,o)()","r<aY>()","@(@,p)","o(aY)","e(aY)","~(@,@)","e(+(e,aa),+(e,aa))","r<e>()","H<e,+(e?,p)>()","~(p)","o(r<e>[e])","e(bq,bq)","H<p,G?>(e[bB?])","o(ar<e,d3>)","l<b0?>()","bl(cB)","e(bm,bm)","o(cE)","o(bR)","~(bR)","b0()","~(aR,p,e)","p(cI)","o(bG)","p(bG)","r<+(e,e)>()","o(bV)","~(H<p,G?>)","bt?()","r<e>(e,e)","c7(e)","r<aM>()","p(bL[p?])","~(aR,r<e>,H<e,e>,e)","p?(e)","e(aM,aM)","p(aD)","0&()","e(p,p)","~(r<ag>)","~(p,r<e>)","~(T,T,e)","p?(p,e?)","~(p)<G?>","o(ci)","o(ca)","o(+(e,aU))","+(r<ag>,H<ad,r<ag>>)(r<ag>,o)","o(O)","o(Z)","~(r<ao>)","e(e,ad)","bB()","~(r<ag>,r<ag>)","e(d0)","aF(e)","~(b3)","e(b3,b3)","d_()","T(T)","@(p)","p(p)","o(r<ao>,e)","o(ao)","o(c9)","0^?(a2,0^?,0^?)<G?>","e(al<@>,al<@>)","o(dN)","bF(bU)"],interceptorsByTag:null,leafTags:null,arrayRti:Symbol("$ti"),rttc:{"2;":(a,b)=>c=>c instanceof A.v&&a.b(c.a)&&b.b(c.b),"2;input,scan":(a,b)=>c=>c instanceof A.eS&&a.b(c.a)&&b.b(c.b),"3;":(a,b,c)=>d=>d instanceof A.az&&a.b(d.a)&&b.b(d.b)&&c.b(d.c),"4;bottom,left,right,top":a=>b=>b instanceof A.by&&A.mX(a,b.a),"5;":a=>b=>b instanceof A.dM&&A.mX(a,b.a),"5;anchor,width,wrap,x,y":a=>b=>b instanceof A.eT&&A.mX(a,b.a)}}
A.rk(v.typeUniverse,JSON.parse('{"fL":"c2","cT":"c2","bD":"c2","uW":"cO","e7":{"o":[],"af":[]},"e9":{"af":[]},"eb":{"aE":[]},"c2":{"aE":[]},"n":{"r":["1"],"C":["1"],"aE":[],"l":["1"],"b6":["1"],"l.E":"1"},"fo":{"ew":[]},"i2":{"n":["1"],"r":["1"],"C":["1"],"aE":[],"l":["1"],"b6":["1"],"l.E":"1"},"cr":{"R":["1"]},"dq":{"T":[],"aD":[],"al":["aD"]},"e8":{"T":[],"e":[],"aD":[],"al":["aD"],"af":[]},"fp":{"T":[],"aD":[],"al":["aD"],"af":[]},"c1":{"p":[],"al":["p"],"iU":[],"b6":["@"],"af":[]},"b1":{"pR":[]},"dt":{"Y":[]},"c_":{"J":["e"],"bx":["e"],"r":["e"],"C":["e"],"l":["e"],"J.E":"e","bx.E":"e","l.E":"e"},"C":{"l":["1"]},"W":{"C":["1"],"l":["1"]},"cS":{"W":["1"],"C":["1"],"l":["1"],"W.E":"1","l.E":"1"},"aH":{"R":["1"]},"bK":{"l":["2"],"l.E":"2"},"e2":{"bK":["1","2"],"C":["2"],"l":["2"],"l.E":"2"},"en":{"R":["2"]},"X":{"W":["2"],"C":["2"],"l":["2"],"W.E":"2","l.E":"2"},"a3":{"l":["1"],"l.E":"1"},"cU":{"R":["1"]},"cu":{"C":["1"],"l":["1"],"l.E":"1"},"e3":{"R":["1"]},"eE":{"l":["1"],"l.E":"1"},"bQ":{"R":["1"]},"e5":{"l":["+(e,1)"],"l.E":"+(e,1)"},"e1":{"e5":["1"],"C":["+(e,1)"],"l":["+(e,1)"],"l.E":"+(e,1)"},"e6":{"R":["+(e,1)"]},"dH":{"J":["1"],"bx":["1"],"r":["1"],"C":["1"],"l":["1"]},"cQ":{"W":["1"],"C":["1"],"l":["1"],"W.E":"1","l.E":"1"},"v":{"d2":[],"aI":[]},"eS":{"d2":[],"aI":[]},"az":{"dL":[],"aI":[]},"by":{"cj":[],"aI":[]},"dM":{"cj":[],"aI":[]},"eT":{"cj":[],"aI":[]},"e0":{"eB":["1","2"],"dP":["1","2"],"dD":["1","2"],"f1":["1","2"],"H":["1","2"]},"dn":{"H":["1","2"]},"ac":{"dn":["1","2"],"H":["1","2"]},"eL":{"l":["1"],"l.E":"1"},"bS":{"R":["1"]},"aB":{"dn":["1","2"],"H":["1","2"]},"dp":{"b_":["1"],"bv":["1"],"C":["1"],"l":["1"]},"aL":{"dp":["1"],"b_":["1"],"bv":["1"],"C":["1"],"l":["1"],"l.E":"1"},"F":{"dp":["1"],"b_":["1"],"bv":["1"],"C":["1"],"l":["1"],"l.E":"1"},"et":{"Y":[]},"fq":{"Y":[]},"fV":{"Y":[]},"bZ":{"cv":[]},"fa":{"cv":[]},"fb":{"cv":[]},"fT":{"cv":[]},"fR":{"cv":[]},"dk":{"cv":[]},"fP":{"Y":[]},"aT":{"S":["1","2"],"iK":["1","2"],"H":["1","2"],"S.K":"1","S.V":"2"},"I":{"C":["1"],"l":["1"],"l.E":"1"},"cM":{"R":["1"]},"ba":{"C":["1"],"l":["1"],"l.E":"1"},"cN":{"R":["1"]},"a9":{"C":["ar<1,2>"],"l":["ar<1,2>"],"l.E":"ar<1,2>"},"cL":{"R":["ar<1,2>"]},"ec":{"aT":["1","2"],"S":["1","2"],"iK":["1","2"],"H":["1","2"],"S.K":"1","S.V":"2"},"cx":{"aT":["1","2"],"S":["1","2"],"iK":["1","2"],"H":["1","2"],"S.K":"1","S.V":"2"},"d2":{"aI":[]},"dL":{"aI":[]},"cj":{"aI":[]},"ea":{"qD":[],"iU":[]},"eN":{"ev":[],"dE":[]},"fW":{"l":["ev"],"l.E":"ev"},"fX":{"R":["ev"]},"fS":{"dE":[]},"hh":{"l":["dE"],"l.E":"dE"},"hi":{"R":["dE"]},"bL":{"bu":[],"b0":[],"J":["e"],"bb":["e"],"r":["e"],"cw":["e"],"C":["e"],"aE":[],"b6":["e"],"l":["e"],"aS":["e"],"af":[],"J.E":"e","l.E":"e","aS.E":"e"},"cO":{"aE":[],"af":[]},"ep":{"aE":[]},"eo":{"nf":[],"aE":[],"af":[]},"bb":{"cw":["1"],"aE":[],"b6":["1"]},"bu":{"J":["e"],"bb":["e"],"r":["e"],"cw":["e"],"C":["e"],"aE":[],"b6":["e"],"l":["e"],"aS":["e"]},"fI":{"bu":[],"J":["e"],"bb":["e"],"r":["e"],"cw":["e"],"C":["e"],"aE":[],"b6":["e"],"l":["e"],"aS":["e"],"af":[],"J.E":"e","l.E":"e","aS.E":"e"},"eq":{"bu":[],"mn":[],"J":["e"],"bb":["e"],"r":["e"],"cw":["e"],"C":["e"],"aE":[],"b6":["e"],"l":["e"],"aS":["e"],"af":[],"J.E":"e","l.E":"e","aS.E":"e"},"fJ":{"bu":[],"mo":[],"J":["e"],"bb":["e"],"r":["e"],"cw":["e"],"C":["e"],"aE":[],"b6":["e"],"l":["e"],"aS":["e"],"af":[],"J.E":"e","l.E":"e","aS.E":"e"},"h4":{"Y":[]},"dO":{"Y":[]},"d4":{"R":["1"]},"ck":{"l":["1"],"l.E":"1"},"aA":{"bW":["1","aA<1>"],"bW.K":"1","bW.1":"aA<1>"},"bd":{"b_":["1"],"nG":["1"],"bv":["1"],"C":["1"],"l":["1"],"l.E":"1"},"bT":{"R":["1"]},"J":{"r":["1"],"C":["1"],"l":["1"]},"S":{"H":["1","2"]},"dD":{"H":["1","2"]},"eB":{"dP":["1","2"],"dD":["1","2"],"f1":["1","2"],"H":["1","2"]},"b_":{"bv":["1"],"C":["1"],"l":["1"]},"eU":{"b_":["1"],"bv":["1"],"C":["1"],"l":["1"]},"eC":{"b_":["1"],"hl":["1"],"bv":["1"],"C":["1"],"l":["1"],"l.E":"1"},"bA":{"R":["3"]},"eV":{"bA":["1","2","1"],"R":["1"],"bA.K":"1","bA.T":"1","bA.1":"2"},"ey":{"b_":["1"],"bv":["1"],"C":["1"],"be":["1","aA<1>"],"l":["1"],"l.E":"1","be.1":"aA<1>","be.K":"1"},"ha":{"S":["p","@"],"H":["p","@"],"S.K":"p","S.V":"@"},"hb":{"W":["p"],"C":["p"],"l":["p"],"W.E":"p","l.E":"p"},"dZ":{"aX":["r<e>","p"],"aX.S":"r<e>"},"ff":{"aX":["p","r<e>"]},"ed":{"Y":[]},"fs":{"Y":[]},"fr":{"aX":["G?","p"],"aX.S":"G?"},"ft":{"aX":["p","r<e>"],"aX.S":"p"},"n9":{"al":["n9"]},"c0":{"al":["c0"]},"T":{"aD":[],"al":["aD"]},"e":{"aD":[],"al":["aD"]},"r":{"C":["1"],"l":["1"]},"aD":{"al":["aD"]},"ev":{"dE":[]},"p":{"al":["p"],"iU":[]},"a7":{"al":["n9"]},"h3":{"P":[]},"f7":{"Y":[]},"eA":{"Y":[]},"bh":{"Y":[]},"bM":{"Y":[]},"fj":{"bM":[],"Y":[]},"eD":{"Y":[]},"fU":{"Y":[]},"cR":{"Y":[]},"fc":{"Y":[]},"fK":{"Y":[]},"ez":{"Y":[]},"fm":{"Y":[]},"eI":{"W":["1"],"C":["1"],"l":["1"],"W.E":"1","l.E":"1"},"dG":{"l":["e"],"l.E":"e"},"fO":{"R":["e"]},"a_":{"qH":[]},"cV":{"P":[]},"dl":{"P":[]},"fk":{"fl":[]},"cP":{"eu":[]},"fH":{"pQ":[]},"ct":{"P":[]},"x":{"P":[]},"bl":{"P":[]},"b7":{"P":[]},"bs":{"P":[]},"cd":{"P":[]},"av":{"P":[]},"c8":{"P":[]},"cF":{"P":[]},"c5":{"P":[]},"cH":{"P":[]},"b8":{"P":[]},"c3":{"P":[]},"h5":{"eu":[]},"Q":{"P":[]},"bE":{"P":[]},"bH":{"P":[]},"aq":{"P":[]},"cD":{"P":[]},"cG":{"P":[]},"a2":{"P":[]},"aa":{"ao":[]},"aF":{"ao":[]},"bo":{"P":[]},"bp":{"P":[]},"ap":{"P":[]},"ad":{"P":[]},"aG":{"P":[]},"cz":{"P":[]},"cK":{"P":[]},"cb":{"P":[]},"O":{"P":[]},"Z":{"P":[]},"dB":{"P":[]},"c4":{"P":[]},"qf":{"r":["e"],"C":["e"],"l":["e"]},"b0":{"r":["e"],"C":["e"],"l":["e"]},"mn":{"r":["e"],"C":["e"],"l":["e"]},"mo":{"r":["e"],"C":["e"],"l":["e"]}}'))
A.rj(v.typeUniverse,JSON.parse('{"C":1,"dH":1,"bb":1,"eU":1,"eW":1,"eX":1,"f2":1,"fd":2,"al":1}'))
var u=(function rtii(){var t=A.K
return{fn:t("dZ"),aO:t("dl"),c:t("aR"),gS:t("c_"),W:t("al<@>"),M:t("aL<p>"),cs:t("c0"),bB:t("C<@>"),fz:t("Y"),Z:t("cv"),v:t("aB<e,p>"),E:t("aB<e,e>"),R:t("F<e>"),e7:t("l<@>"),fm:t("l<e>"),j:t("n<aR>"),Y:t("n<ao>"),bP:t("n<cy>"),b0:t("n<ap>"),lO:t("n<du>"),lI:t("n<cB>"),id:t("n<b7>"),ce:t("n<ee>"),cb:t("n<ef>"),dc:t("n<c6>"),pl:t("n<eg>"),al:t("n<cE>"),k7:t("n<a8>"),ey:t("n<bm>"),no:t("n<dv>"),m7:t("n<aY>"),mk:t("n<b9>"),nN:t("n<eh>"),j0:t("n<dx>"),be:t("n<bG>"),b8:t("n<ej>"),aH:t("n<cI>"),oL:t("n<c9>"),iK:t("n<dy>"),bs:t("n<dz>"),l:t("n<aZ>"),ff:t("n<cK>"),fZ:t("n<br>"),h:t("n<aw>"),f8:t("n<ad>"),aB:t("n<aU>"),gc:t("n<ca>"),D:t("n<bs>"),lP:t("n<aM>"),iC:t("n<ce>"),ja:t("n<em>"),mU:t("n<r<ao>>"),mR:t("n<r<dI>>"),fU:t("n<+(T,T)>"),il:t("n<+(e,aa)>"),n:t("n<+(e,e)>"),mO:t("n<+(e,e,e)>"),jy:t("n<+bottom,left,right,top(T,T,T,T)>"),jU:t("n<+(e,e,e,e,hg)>"),s:t("n<p>"),a:t("n<b0>"),pc:t("n<bR>"),ee:t("n<cW>"),n3:t("n<h6>"),e6:t("n<eH>"),gi:t("n<dI>"),lL:t("n<b3>"),aj:t("n<bU>"),aP:t("n<ci>"),b_:t("n<bV>"),p8:t("n<d0>"),jb:t("n<hf>"),G:t("n<ag>"),u:t("n<o>"),x:t("n<T>"),dG:t("n<@>"),t:t("n<e>"),kN:t("n<e?>"),iy:t("b6<@>"),T:t("e9"),bp:t("aE"),dY:t("bD"),dX:t("cw<@>"),mT:t("ec<bF,dw>"),m:t("ao"),oi:t("cy"),e:t("bk"),d:t("ap"),hr:t("cA"),js:t("du"),oA:t("cB"),gF:t("x"),mH:t("b7"),n1:t("fw"),ic:t("ee"),jS:t("ef"),V:t("c6"),oy:t("eg"),ix:t("cE"),lD:t("a8"),hN:t("c7"),n9:t("bm"),dW:t("dv"),kI:t("a2"),H:t("aY"),cp:t("bF"),aF:t("b9"),dw:t("eh"),ly:t("dx"),ks:t("bG"),hw:t("ei"),b:t("aa"),iH:t("ej"),mM:t("cI"),ek:t("c9"),bZ:t("dy"),jn:t("cJ"),iv:t("dz"),C:t("aZ"),ch:t("aq"),kE:t("bq"),it:t("aF"),J:t("aG"),r:t("br"),nm:t("aw"),f3:t("Z"),hC:t("ad"),ez:t("O"),f:t("aU"),o:t("ca"),kK:t("fG"),o6:t("bs"),g:t("aM"),pj:t("ce"),oI:t("em"),_:t("Q"),mA:t("r<aR>"),Q:t("r<ao>"),gh:t("r<bm>"),g_:t("r<aY>"),aI:t("r<dy>"),bN:t("r<aM>"),eF:t("r<r<ao>>"),nE:t("r<+(T,T)>"),cA:t("r<+(e,e)>"),p6:t("r<bU>"),A:t("r<ag>"),bd:t("r<T>"),gs:t("r<@>"),L:t("r<e>"),he:t("ar<e,d3>"),oh:t("H<p,aR>"),av:t("H<@,@>"),ou:t("H<e,bF>"),mV:t("H<e,e>"),c_:t("H<ap,e?>"),O:t("H<p,G?>"),mY:t("H<e,+(e?,p)>"),aN:t("X<T,T>"),k5:t("X<e,p>"),bD:t("bu"),hD:t("bL"),P:t("es"),K:t("G"),f7:t("bM"),lZ:t("uX"),aK:t("+()"),fi:t("+(+(o,e),e)"),w:t("+(o,e)"),iN:t("+(e,aa)"),dx:t("+(e,aU)"),k:t("+(e,e)"),os:t("+(e?,p)"),dR:t("+(+(o,e),e,e)"),n4:t("+(o,e,e)"),iU:t("+(e,e,o)"),lu:t("ev"),li:t("cQ<ca>"),hF:t("cQ<p>"),cr:t("dG"),nO:t("bv<e>"),N:t("p"),nJ:t("p(e)"),aJ:t("af"),p:t("b0"),cx:t("cT"),cC:t("a3<Z>"),ca:t("a3<O>"),cF:t("a3<p>"),cR:t("eE<aa>"),np:t("bQ<aa>"),dN:t("bQ<aF>"),mb:t("bR"),kg:t("a7"),ai:t("h_"),ft:t("h0"),cB:t("h2"),a5:t("dI"),ln:t("eJ"),ad:t("b3"),ih:t("bU"),mB:t("ci"),eI:t("bV"),dt:t("d_"),mX:t("eR"),aV:t("bz"),B:t("ag"),fO:t("d3"),er:t("ck<b0?>"),iS:t("bX"),hp:t("bB"),f0:t("dN"),y:t("o"),k3:t("o(Z)"),eA:t("o(O)"),dA:t("o(p)"),i:t("T"),jY:t("T(T)"),z:t("@"),S:t("e"),gK:t("nq<es>?"),cV:t("aE?"),nQ:t("cD?"),fe:t("fD?"),g6:t("cJ?"),gt:t("r<bq>?"),m8:t("r<+bottom,left,right,top(T,T,T,T)>?"),mi:t("r<@>?"),b1:t("H<ap,bk>?"),hX:t("H<aG,bk>?"),dI:t("H<e,cJ>?"),F:t("H<e,e>?"),bn:t("H<ap,e?>?"),h9:t("H<p,G?>?"),cM:t("H<e,H<ap,e?>>?"),X:t("G?"),lH:t("bv<e>?"),jv:t("p?"),nh:t("b0?"),oP:t("h1?"),fg:t("h9?"),U:t("hc?"),q:t("bX?"),jw:t("hj?"),o9:t("o?"),jX:t("T?"),I:t("e?"),jh:t("aD?"),cZ:t("aD"),lc:t("~(p,@)")}})();(function constants(){var t=hunkHelpers.makeConstList
B.ki=J.fn.prototype
B.a=J.n.prototype
B.bt=J.e7.prototype
B.c=J.e8.prototype
B.j=J.dq.prototype
B.e=J.c1.prototype
B.kj=J.bD.prototype
B.kk=J.eb.prototype
B.aT=A.eo.prototype
B.ac=A.eq.prototype
B.f=A.bL.prototype
B.cM=J.fL.prototype
B.aV=J.cT.prototype
B.C=new A.dl(0,"littleEndian")
B.ai=new A.dl(1,"bigEndian")
B.cS=new A.hv()
B.aW=new A.dZ()
B.cT=new A.e3(A.K("e3<0&>"))
B.aX=new A.fm()
B.aY=function getTagFallback(o) {
  var s = Object.prototype.toString.call(o);
  return s.substring(8, s.length - 1);
}
B.cU=function() {
  var toStringFunction = Object.prototype.toString;
  function getTag(o) {
    var s = toStringFunction.call(o);
    return s.substring(8, s.length - 1);
  }
  function getUnknownTag(object, tag) {
    if (/^HTML[A-Z].*Element$/.test(tag)) {
      var name = toStringFunction.call(object);
      if (name == "[object Object]") return null;
      return "HTMLElement";
    }
  }
  function getUnknownTagGenericBrowser(object, tag) {
    if (object instanceof HTMLElement) return "HTMLElement";
    return getUnknownTag(object, tag);
  }
  function prototypeForTag(tag) {
    if (typeof window == "undefined") return null;
    if (typeof window[tag] == "undefined") return null;
    var constructor = window[tag];
    if (typeof constructor != "function") return null;
    return constructor.prototype;
  }
  function discriminator(tag) { return null; }
  var isBrowser = typeof HTMLElement == "function";
  return {
    getTag: getTag,
    getUnknownTag: isBrowser ? getUnknownTagGenericBrowser : getUnknownTag,
    prototypeForTag: prototypeForTag,
    discriminator: discriminator };
}
B.cZ=function(getTagFallback) {
  return function(hooks) {
    if (typeof navigator != "object") return hooks;
    var userAgent = navigator.userAgent;
    if (typeof userAgent != "string") return hooks;
    if (userAgent.indexOf("DumpRenderTree") >= 0) return hooks;
    if (userAgent.indexOf("Chrome") >= 0) {
      function confirm(p) {
        return typeof window == "object" && window[p] && window[p].name == p;
      }
      if (confirm("Window") && confirm("HTMLElement")) return hooks;
    }
    hooks.getTag = getTagFallback;
  };
}
B.cV=function(hooks) {
  if (typeof dartExperimentalFixupGetTag != "function") return hooks;
  hooks.getTag = dartExperimentalFixupGetTag(hooks.getTag);
}
B.cY=function(hooks) {
  if (typeof navigator != "object") return hooks;
  var userAgent = navigator.userAgent;
  if (typeof userAgent != "string") return hooks;
  if (userAgent.indexOf("Firefox") == -1) return hooks;
  var getTag = hooks.getTag;
  var quickMap = {
    "BeforeUnloadEvent": "Event",
    "DataTransfer": "Clipboard",
    "GeoGeolocation": "Geolocation",
    "Location": "!Location",
    "WorkerMessageEvent": "MessageEvent",
    "XMLDocument": "!Document"};
  function getTagFirefox(o) {
    var tag = getTag(o);
    return quickMap[tag] || tag;
  }
  hooks.getTag = getTagFirefox;
}
B.cX=function(hooks) {
  if (typeof navigator != "object") return hooks;
  var userAgent = navigator.userAgent;
  if (typeof userAgent != "string") return hooks;
  if (userAgent.indexOf("Trident/") == -1) return hooks;
  var getTag = hooks.getTag;
  var quickMap = {
    "BeforeUnloadEvent": "Event",
    "DataTransfer": "Clipboard",
    "HTMLDDElement": "HTMLElement",
    "HTMLDTElement": "HTMLElement",
    "HTMLPhraseElement": "HTMLElement",
    "Position": "Geoposition"
  };
  function getTagIE(o) {
    var tag = getTag(o);
    var newTag = quickMap[tag];
    if (newTag) return newTag;
    if (tag == "Object") {
      if (window.DataView && (o instanceof window.DataView)) return "DataView";
    }
    return tag;
  }
  function prototypeForTagIE(tag) {
    var constructor = window[tag];
    if (constructor == null) return null;
    return constructor.prototype;
  }
  hooks.getTag = getTagIE;
  hooks.prototypeForTag = prototypeForTagIE;
}
B.cW=function(hooks) {
  var getTag = hooks.getTag;
  var prototypeForTag = hooks.prototypeForTag;
  function getTagFixed(o) {
    var tag = getTag(o);
    if (tag == "Document") {
      if (!!o.xmlVersion) return "!Document";
      return "!HTMLDocument";
    }
    return tag;
  }
  function prototypeForTagFixed(tag) {
    if (tag == "Document") return null;
    return prototypeForTag(tag);
  }
  hooks.getTag = getTagFixed;
  hooks.prototypeForTag = prototypeForTagFixed;
}
B.aZ=function(hooks) { return hooks; }

B.aj=new A.fr()
B.d_=new A.ft()
B.o4=t([],u.n)
B.d0=new A.fx()
B.d1=new A.fK()
B.d=new A.iV()
B.b_=new A.iY()
B.ak=new A.hn()
B.d2=new A.lk()
B.d3=new A.U("Invalid or cyclic DIFAT sector")
B.d4=new A.U("Invalid or cyclic allocation chain")
B.d5=new A.U("Compound metadata sectors overlap")
B.d6=new A.U("Invalid or repeated FAT sector")
B.d7=new A.U("Truncated mini stream")
B.d8=new A.U("Truncated FAT stream")
B.d9=new A.U("CFBF header is shorter than 512 bytes")
B.da=new A.U("Compound stream cannot have children")
B.db=new A.U("Stream allocation has multiple owners")
B.dc=new A.U("Inconsistent directory sector count")
B.dd=new A.U("Unsupported compound-file geometry")
B.de=new A.U("Invalid compound allocation chain")
B.df=new A.U("Compound directory has a cycle or shared child")
B.dg=new A.U("Inconsistent mini FAT sector count")
B.dh=new A.U("Invalid compound root directory")
B.di=new A.U("Stream entry does not match this directory")
B.dj=new A.U("Mini stream exceeds container")
B.dk=new A.U("Invalid CFBF signature")
B.b0=new A.U("Stream size exceeds its compound container")
B.dl=new A.U("Storage entry does not match this directory")
B.dm=new A.U("Inconsistent FAT or DIFAT sector count")
B.dn=new A.U("Invalid or duplicate compound directory entry")
B.dp=new A.U("Sector chain cycle detected")
B.dq=new A.U("Stream size exceeds the portable integer range")
B.b1=new A.ct(0,"empty")
B.m=new A.ct(1,"storage")
B.t=new A.ct(2,"stream")
B.k=new A.ct(3,"root")
B.dr=new A.c("Unclosed Word table at header boundary.",null,null)
B.ds=new A.c("Invalid Word 1.x/2.x text extent.",null,null)
B.h=new A.c("Truncated metafile structure.",null,null)
B.dt=new A.c("Invalid Word symbol font index.",null,null)
B.du=new A.c("Cyclic Word contextual text style.",null,null)
B.dv=new A.c("Unmatched Word field end.",null,null)
B.dw=new A.c("Invalid reusable Word textbox.",null,null)
B.dx=new A.c("Word character has no text piece.",null,null)
B.dy=new A.c("Invalid or oversized compound sector chain",null,null)
B.dz=new A.c("Invalid Word table column count.",null,null)
B.dA=new A.c("Invalid Word field end.",null,null)
B.dB=new A.c("Invalid Word preview tab interval.",null,null)
B.dC=new A.c("Word formatting bins are not ordered.",null,null)
B.dD=new A.c("Word formatting runs are not ordered.",null,null)
B.dE=new A.c("Invalid OfficeArt cubic vertex count.",null,null)
B.dF=new A.c("Invalid Word reference table size.",null,null)
B.dG=new A.c("Invalid Word table column width.",null,null)
B.dH=new A.c("Invalid or duplicate Word line number style.",null,null)
B.dI=new A.c("Invalid Word numbering start override.",null,null)
B.D=new A.c("Invalid Word twip measurement.",null,null)
B.dJ=new A.c("Invalid delayed OfficeArt BLIP reference.",null,null)
B.dK=new A.c("Inconsistent EMF record count or end.",null,null)
B.dL=new A.c("Invalid Word property-revision record.",null,null)
B.dM=new A.c("Inconsistent delayed OfficeArt BLIP size.",null,null)
B.dN=new A.c("Invalid Word list label placeholders.",null,null)
B.b2=new A.c("Unresolved Word textbox shape reference.",null,null)
B.dO=new A.c("Truncated Word document settings.",null,null)
B.dP=new A.c("Invalid Word binary-data header.",null,null)
B.dQ=new A.c("Truncated OfficeArt record header.",null,null)
B.dR=new A.c("Invalid Word comment-parent relationship.",null,null)
B.dS=new A.c("Invalid Word shading operand.",null,null)
B.dT=new A.c("Invalid Word border operand.",null,null)
B.dU=new A.c("Unexpected OfficeArt property data.",null,null)
B.dV=new A.c("Invalid Word cell no-wrap operand.",null,null)
B.dW=new A.c("Invalid Word text style condition.",null,null)
B.b3=new A.c("Word field visibility is too complex.",null,null)
B.dX=new A.c("Unresolved Word annotation presentation.",null,null)
B.dY=new A.c("Word column properties exceed column count.",null,null)
B.dZ=new A.c("Unexpected Word font table data.",null,null)
B.e_=new A.c("Word textbox first-shape references do not agree.",null,null)
B.e0=new A.c("Inconsistent compound directory count",null,null)
B.e1=new A.c("Word field table does not match its text.",null,null)
B.e2=new A.c("Invalid Word page dimension.",null,null)
B.e3=new A.c("Oversized compound allocation table",null,null)
B.e4=new A.c("Invalid Word table terminator.",null,null)
B.al=new A.c("Invalid WordPerfect code.",null,null)
B.e5=new A.c("Invalid Word section layout property.",null,null)
B.e6=new A.c("Invalid Word cell-alignment range.",null,null)
B.S=new A.c("Invalid UTF-16 in Word text.",null,null)
B.e7=new A.c("Word runs exceed the preview complexity limit.",null,null)
B.e8=new A.c("Word field metadata exceeds the text size limit.",null,null)
B.e9=new A.c("Conditional Word cell border outside condition.",null,null)
B.am=new A.c("Incomplete Word textbox shape chain.",null,null)
B.ea=new A.c("Invalid UTF-16 at a Word story boundary.",null,null)
B.eb=new A.c("Invalid Word column count.",null,null)
B.ec=new A.c("Invalid Word piece properties.",null,null)
B.ed=new A.c("Invalid final Word drawing-anchor position.",null,null)
B.ee=new A.c("Word table marker has no containing table.",null,null)
B.ef=new A.c("Invalid Word numbering revision placeholder.",null,null)
B.eg=new A.c("Invalid Word bookmark-end reference.",null,null)
B.z=new A.c("Word media exceeds the item limit.",null,null)
B.eh=new A.c("Word revision author exceeds the size limit.",null,null)
B.ei=new A.c("Word embedded storage is nested too deeply.",null,null)
B.ej=new A.c("Invalid OfficeArt ink envelope identity.",null,null)
B.ek=new A.c("Invalid or duplicate OfficeArt shape identifier.",null,null)
B.an=new A.c("Invalid Word cell border range.",null,null)
B.el=new A.c("Invalid Word style paragraph properties.",null,null)
B.em=new A.c("Invalid Huffman code length",null,null)
B.en=new A.c("Truncated Word compatibility settings.",null,null)
B.eo=new A.c("Compound sector outside its container",null,null)
B.ep=new A.c("Inconsistent WMF maximum record or end.",null,null)
B.eq=new A.c("Word section has no terminating section mark.",null,null)
B.er=new A.c("Unsupported compound-file header",null,null)
B.es=new A.c("Invalid Word section break.",null,null)
B.et=new A.c("Invalid control character in Word list label.",null,null)
B.eu=new A.c("Unmatched Word revision field boundary.",null,null)
B.ev=new A.c("Invalid Word field marker.",null,null)
B.ao=new A.c("Truncated Word text properties.",null,null)
B.ew=new A.c("Metafile points exceed their extent or limit.",null,null)
B.ex=new A.c("Word comment markers do not match their references.",null,null)
B.ey=new A.c("Word indirect properties are nested too deeply.",null,null)
B.ez=new A.c("Invalid OfficeArt metafile checksum.",null,null)
B.eA=new A.c("OfficeArt array exceeds its element limit.",null,null)
B.eB=new A.c("Word table deletion removes every cell.",null,null)
B.eC=new A.c("Invalid Word list definition count.",null,null)
B.eE=new A.c("Invalid Word font table size.",null,null)
B.eD=new A.c("Invalid Word formatting page.",null,null)
B.eF=new A.c("Invalid Word bullet label.",null,null)
B.eG=new A.c("Invalid Word field separator.",null,null)
B.eH=new A.c("Invalid Word piece-property reference.",null,null)
B.eI=new A.c("Invalid Word bookmark name length.",null,null)
B.eJ=new A.c("Unresolved Word textbox chain length.",null,null)
B.eK=new A.c("Invalid Word extended comment records.",null,null)
B.eL=new A.c("Invalid Word numbering revision text length.",null,null)
B.eM=new A.c("Invalid Word row border operand.",null,null)
B.eN=new A.c("Invalid Word vertical text position.",null,null)
B.eO=new A.c("Word fields exceed the complexity limit.",null,null)
B.eP=new A.c("Invalid Word table direction.",null,null)
B.eQ=new A.c("Invalid Word list-level format.",null,null)
B.eR=new A.c("Invalid Word bookmark name table.",null,null)
B.eS=new A.c("Invalid Word table alignment.",null,null)
B.l=new A.c("Invalid Word Boolean property.",null,null)
B.b4=new A.c("This is not a Word binary document.",null,null)
B.eT=new A.c("Invalid EMF palette extent.",null,null)
B.eU=new A.c("Invalid Word media character range.",null,null)
B.eV=new A.c("Invalid Word stylesheet header.",null,null)
B.eW=new A.c("Missing Word contextual text style.",null,null)
B.ap=new A.c("Word text positions are not ordered.",null,null)
B.eX=new A.c("Invalid OfficeArt close segment.",null,null)
B.eY=new A.c("Invalid OfficeArt drawing-group container.",null,null)
B.J=new A.c("Word tables are nested too deeply.",null,null)
B.eZ=new A.c("Invalid or duplicate Word list-level override.",null,null)
B.f_=new A.c("Word numbering label exceeds the size limit.",null,null)
B.f0=new A.c("Word header content is not a complete paragraph.",null,null)
B.b5=new A.c("Word story previews exceed the output limit.",null,null)
B.f2=new A.c("Invalid Word display-field revision length.",null,null)
B.f1=new A.c("Invalid Word display-field revision record.",null,null)
B.f3=new A.c("Invalid Word extended comment evidence.",null,null)
B.f4=new A.c("Word note reference does not match its marker.",null,null)
B.f5=new A.c("Invalid Word formatting bin table.",null,null)
B.f6=new A.c("Invalid Word table row height.",null,null)
B.f7=new A.c("Invalid Word numbering level.",null,null)
B.f8=new A.c("Inconsistent embedded OfficeArt BLIP size.",null,null)
B.f9=new A.c("Invalid or reused metafile object handle.",null,null)
B.fa=new A.c("Invalid EMF description extent.",null,null)
B.fb=new A.c("Invalid Word list-instance reference.",null,null)
B.fc=new A.c("Invalid Word drawing-anchor layout.",null,null)
B.fd=new A.c("Word table width exceeds the allowed range.",null,null)
B.b=new A.c("Truncated Word binary document.",null,null)
B.fe=new A.c("Truncated Word text style condition.",null,null)
B.ff=new A.c("Invalid Word numbering definition.",null,null)
B.fg=new A.c("Invalid Word FIB extension version.",null,null)
B.fh=new A.c("Missing Word comment range.",null,null)
B.fi=new A.c("Word note references do not match their text ranges.",null,null)
B.fj=new A.c("Invalid Word shading pattern.",null,null)
B.fk=new A.c("Invalid Word page orientation.",null,null)
B.fl=new A.c("Word header stories do not match the sections.",null,null)
B.fm=new A.c("Word field lies outside its document part.",null,null)
B.aq=new A.c("Invalid Word text piece count or start.",null,null)
B.ar=new A.c("Ambiguous Word shape anchor.",null,null)
B.fn=new A.c("Unmatched Word field separator.",null,null)
B.fo=new A.c("Invalid OfficeArt zlib header.",null,null)
B.fp=new A.c("Invalid Word section table.",null,null)
B.fr=new A.c("Invalid Word compatibility block size.",null,null)
B.fq=new A.c("Invalid Word compatibility provenance.",null,null)
B.fs=new A.c("Invalid Word underline style.",null,null)
B.ft=new A.c("Referenced Word object pool is missing.",null,null)
B.fu=new A.c("Word style name exceeds the size limit.",null,null)
B.fv=new A.c("Truncated OfficeArt metafile compression.",null,null)
B.fw=new A.c("Unterminated Word style name.",null,null)
B.fx=new A.c("Word revision metadata exceeds the size limit.",null,null)
B.fy=new A.c("Duplicate Word comment bookmark tag.",null,null)
B.fz=new A.c("Invalid Word column bookmark range.",null,null)
B.fA=new A.c("Unclosed Word revision field.",null,null)
B.fB=new A.c("Word comment references do not match their text.",null,null)
B.fC=new A.c("Ambiguous Word preview image anchor.",null,null)
B.as=new A.c("Invalid cached Word field result.",null,null)
B.fD=new A.c("Invalid Word numbering field range.",null,null)
B.fE=new A.c("Truncated Word formatting properties.",null,null)
B.fF=new A.c("Invalid Word table property length.",null,null)
B.fG=new A.c("Repeated compound allocation table",null,null)
B.fH=new A.c("Invalid metafile affine transform.",null,null)
B.fI=new A.c("Invalid OfficeArt ink envelope byte count.",null,null)
B.b6=new A.c("Compound stream exceeds its container",null,null)
B.fJ=new A.c("Invalid Word numbering continuation.",null,null)
B.fK=new A.c("Invalid Word preview table alignment.",null,null)
B.fL=new A.c("Invalid Word tab deletion positions.",null,null)
B.fM=new A.c("Invalid Word formatting property offset.",null,null)
B.fN=new A.c("Invalid Word custom tab stop.",null,null)
B.b7=new A.c("Unaligned Word character formatting.",null,null)
B.fO=new A.c("Unexpected Word revision-author data.",null,null)
B.fP=new A.c("Invalid Word 1.x/2.x text length.",null,null)
B.K=new A.c("Word text exceeds the preview size limit.",null,null)
B.fQ=new A.c("Invalid Word preferred cell-width operand.",null,null)
B.b8=new A.c("Invalid Word text piece offset.",null,null)
B.b9=new A.c("Missing or invalid Word textbox ranges.",null,null)
B.fR=new A.c("Invalid or duplicate Word list identity.",null,null)
B.fS=new A.c("Word numbering labels exceed the preview limit.",null,null)
B.fT=new A.c("Invalid Word preview paragraph range.",null,null)
B.fU=new A.c("Metafile pen exceeds its width limit.",null,null)
B.fV=new A.c("Reversed Word bookmark range.",null,null)
B.fW=new A.c("Noncomplex OfficeArt ink must be absent.",null,null)
B.fX=new A.c("Invalid Word color value.",null,null)
B.ba=new A.c("Word properties exceed the preview complexity limit.",null,null)
B.fY=new A.c("Cyclic or excessive Word style inheritance.",null,null)
B.fZ=new A.c("Invalid Word user-variable table.",null,null)
B.h_=new A.c("Invalid Word cell border width.",null,null)
B.h0=new A.c("Invalid Word outline level.",null,null)
B.bb=new A.c("Invalid Word cell alignment.",null,null)
B.h1=new A.c("Word formatting runs exceed the preview complexity limit.",null,null)
B.h2=new A.c("Word document grid has no line pitch.",null,null)
B.h3=new A.c("Invalid Word paragraph border type.",null,null)
B.h4=new A.c("Invalid Word list label placeholder.",null,null)
B.h5=new A.c("Word section table does not cover the body.",null,null)
B.h6=new A.c("Invalid OfficeArt drawing container.",null,null)
B.h7=new A.c("Invalid or duplicate Word drawing story.",null,null)
B.h8=new A.c("Incomplete unequal Word page columns.",null,null)
B.h9=new A.c("OfficeArt ink exceeds its byte limit.",null,null)
B.ha=new A.c("Duplicate OfficeArt property identifier.",null,null)
B.at=new A.c("Invalid Word text piece table size.",null,null)
B.hb=new A.c("Unclosed Word object field.",null,null)
B.hc=new A.c("Invalid Word font size.",null,null)
B.hd=new A.c("Word section positions are not ordered.",null,null)
B.he=new A.c("Word bookmark crosses or misses a referenced story.",null,null)
B.hf=new A.c("Truncated compound file",null,null)
B.hg=new A.c("Word table cell count does not match its row.",null,null)
B.hh=new A.c("Truncated early Word document.",null,null)
B.hi=new A.c("Invalid Word preview table origin.",null,null)
B.hj=new A.c("Invalid Word document note numbering.",null,null)
B.hk=new A.c("Incomplete OfficeArt path references.",null,null)
B.hl=new A.c("Referenced Word data stream is missing.",null,null)
B.hm=new A.c("Compound allocation-table cycle",null,null)
B.hn=new A.c("Invalid Word FIB array lengths.",null,null)
B.ho=new A.c("Duplicate Word preview image identifier.",null,null)
B.hp=new A.c("Invalid Word list-instance character position.",null,null)
B.hq=new A.c("Invalid Word tab-stop operand.",null,null)
B.hr=new A.c("Invalid or oversized OfficeArt metafile.",null,null)
B.hs=new A.c("Duplicate Word bookmark name.",null,null)
B.ht=new A.c("Invalid metafile fill mode.",null,null)
B.hu=new A.c("Word bookmark names are missing.",null,null)
B.hv=new A.c("Invalid Word stylesheet size.",null,null)
B.hw=new A.c("Missing metafile object handle.",null,null)
B.hx=new A.c("Invalid Word paragraph property size.",null,null)
B.hy=new A.c("Compound file exceeds the preview size limit",null,null)
B.au=new A.c("This older Word binary version is not supported. Save it as DOCX.",null,null)
B.hz=new A.c("Word field crosses a story boundary.",null,null)
B.hA=new A.c("Invalid or oversized metafile polygon.",null,null)
B.hB=new A.c("Invalid Word preview image anchor.",null,null)
B.hC=new A.c("Invalid Word preview tab stops.",null,null)
B.hD=new A.c("OfficeArt shape has no identifier.",null,null)
B.T=new A.c("Invalid Word drawing-to-textbox reference.",null,null)
B.hE=new A.c("Invalid Word table nesting.",null,null)
B.hF=new A.c("OfficeArt metafile exceeds its output limit.",null,null)
B.hG=new A.c("Missing deleted metafile object.",null,null)
B.hH=new A.c("Word preview media exceeds its item limit.",null,null)
B.hI=new A.c("Missing Word comment author.",null,null)
B.hJ=new A.c("Word user variables exceed their limit.",null,null)
B.hL=new A.c("Invalid Word FIB long count.",null,null)
B.hK=new A.c("Invalid Word FIB word count.",null,null)
B.hM=new A.c("Invalid Word table style condition.",null,null)
B.hN=new A.c("Invalid Word table origin offset.",null,null)
B.hO=new A.c("Unexpected inline Word picture record.",null,null)
B.hP=new A.c("Word list instances exceed the complexity limit.",null,null)
B.bc=new A.c("Metafile exceeds its record limit.",null,null)
B.bd=new A.c("Invalid shared Word header textbox.",null,null)
B.u=new A.c("Word formatting exceeds the preview complexity limit.",null,null)
B.hQ=new A.c("Invalid Word comment author table.",null,null)
B.hR=new A.c("Invalid Word cell text flow.",null,null)
B.hS=new A.c("Invalid Word drawing-anchor character.",null,null)
B.hT=new A.c("Truncated or trailing OfficeArt deflate.",null,null)
B.hU=new A.c("options must be a JSON object",null,null)
B.hV=new A.c("Duplicate Word user-variable name.",null,null)
B.hW=new A.c("Invalid Word text position.",null,null)
B.hX=new A.c("Word variable name exceeds its limit.",null,null)
B.be=new A.c("Invalid Word tab-stop count.",null,null)
B.bf=new A.c("Invalid Word FIB offset count.",null,null)
B.hY=new A.c("Invalid Word table absolute position.",null,null)
B.hZ=new A.c("Invalid metafile deflate back-reference.",null,null)
B.i_=new A.c("Word display-field revision is not attached to a LISTNUM field.",null,null)
B.i0=new A.c("Invalid Word cell margin size.",null,null)
B.bg=new A.c("Word numbering is too complex.",null,null)
B.av=new A.c("Word has no valid text piece table.",null,null)
B.i1=new A.c("Incomplete Huffman table",null,null)
B.i2=new A.c("Word table has too many cells.",null,null)
B.i3=new A.c("Unclosed Word field.",null,null)
B.i4=new A.c("Invalid EMF record header.",null,null)
B.i5=new A.c("Metafile object table is full.",null,null)
B.i6=new A.c("Zero metafile mapping extent.",null,null)
B.i7=new A.c("Word note references have no note story.",null,null)
B.i8=new A.c("Invalid Word revision field boundary.",null,null)
B.i9=new A.c("Word preview has too many tab stops.",null,null)
B.ia=new A.c("OfficeArt geometry exceeds its complexity limit.",null,null)
B.ib=new A.c("Invalid OfficeArt BLIP name size.",null,null)
B.ic=new A.c("Expected an OfficeArt shape container.",null,null)
B.id=new A.c("Metafile coordinate exceeds its limit.",null,null)
B.ie=new A.c("Invalid Word note reference or terminator.",null,null)
B.ig=new A.c("Invalid Word preferred cell width.",null,null)
B.ih=new A.c("This Word 6/95 character encoding is not supported. Save it as DOCX or Unicode text.",null,null)
B.ii=new A.c("Inconsistent compound mini FAT count",null,null)
B.ij=new A.c("Invalid OfficeArt textbox identifier.",null,null)
B.ik=new A.c("Invalid Word object field table.",null,null)
B.il=new A.c("Invalid metafile arc direction.",null,null)
B.bh=new A.c("Invalid compressed Word text offset.",null,null)
B.im=new A.c("Invalid OfficeArt BLIP entry version.",null,null)
B.io=new A.c("Unterminated Word table row.",null,null)
B.ip=new A.c("OfficeArt records exceed their complexity limit.",null,null)
B.iq=new A.c("Invalid placeable WMF header.",null,null)
B.A=new A.c("Word HTML preview is too complex.",null,null)
B.ir=new A.c("Invalid Word list paragraph style.",null,null)
B.is=new A.c("Word text has no referenced formatting run.",null,null)
B.it=new A.c("Unexpected Word bookmark data.",null,null)
B.iu=new A.c("Invalid metafile restored state.",null,null)
B.iv=new A.c("Invalid Word default table-style indent.",null,null)
B.iw=new A.c("Invalid Word section start.",null,null)
B.ix=new A.c("Unclosed Word table at note boundary.",null,null)
B.iy=new A.c("Invalid Word list-instance index.",null,null)
B.iz=new A.c("Invalid Word paragraph alignment.",null,null)
B.iA=new A.c("Invalid Word preview border dimensions.",null,null)
B.iB=new A.c("Inconsistent OfficeArt metafile length.",null,null)
B.aw=new A.c("Word stories exceed the text size limit.",null,null)
B.iC=new A.c("Invalid Word table cell descriptors.",null,null)
B.iD=new A.c("Word media references exceed their limit.",null,null)
B.iE=new A.c("Invalid Word formatting toggle.",null,null)
B.ax=new A.c("Invalid Word color index.",null,null)
B.iG=new A.c("Invalid Word comment bookmark class.",null,null)
B.iF=new A.c("Invalid Word comment bookmark table.",null,null)
B.iH=new A.c("Invalid Word table nesting adjustment.",null,null)
B.bi=new A.c("Invalid Word numbering revision record.",null,null)
B.iI=new A.c("Metafile polygon counts exceed their extent or limit.",null,null)
B.iJ=new A.c("Invalid OfficeArt array extent.",null,null)
B.iK=new A.c("Unterminated Word font name.",null,null)
B.bj=new A.c("Word HTML preview exceeds its size limit.",null,null)
B.iL=new A.c("Invalid Word list label placeholder offset.",null,null)
B.iM=new A.c("Invalid Word symbol preview text.",null,null)
B.iN=new A.c("Cyclic Word indirect properties.",null,null)
B.iO=new A.c("Invalid early Word text extent.",null,null)
B.iP=new A.c("Invalid Word table cell range.",null,null)
B.iQ=new A.c("Unmatched Word field marker.",null,null)
B.iR=new A.c("Invalid Word kerning threshold.",null,null)
B.ay=new A.c("Word text is incomplete.",null,null)
B.iS=new A.c("Unterminated Word table cell.",null,null)
B.iT=new A.c("Unsupported path-like compound entry name.",null,null)
B.bk=new A.c("Word media exceeds the preserved-byte limit.",null,null)
B.iU=new A.c("Invalid Word table cell insertion.",null,null)
B.iV=new A.c("Word list levels exceed the complexity limit.",null,null)
B.iW=new A.c("Invalid Word font record.",null,null)
B.iX=new A.c("Invalid Word preview kerning threshold.",null,null)
B.iY=new A.c("Invalid EMF end record.",null,null)
B.iZ=new A.c("Invalid Word textbox next-shape chain.",null,null)
B.j_=new A.c("OfficeArt ink Boolean properties are complex.",null,null)
B.j0=new A.c("Invalid Word preview row height.",null,null)
B.j1=new A.c("Word tab-stop count exceeds the limit.",null,null)
B.j2=new A.c("Invalid Word line-spacing value.",null,null)
B.j3=new A.c("Invalid Word list start value.",null,null)
B.j4=new A.c("Word header has no guard paragraph mark.",null,null)
B.j5=new A.c("Word comment bookmark tags are missing.",null,null)
B.j6=new A.c("OfficeArt complex path has no segments.",null,null)
B.j7=new A.c("Word drawing references a missing BLIP.",null,null)
B.j8=new A.c("Compound stream exceeds the preview size limit",null,null)
B.j9=new A.c("Invalid Word list level.",null,null)
B.ja=new A.c("Invalid Word table-style property group.",null,null)
B.jb=new A.c("Referenced Word object storage is missing.",null,null)
B.jc=new A.c("Invalid Word table-cell shading array.",null,null)
B.jd=new A.c("Truncated WordPerfect document.",null,null)
B.je=new A.c("Invalid OfficeArt ink envelope extent.",null,null)
B.jf=new A.c("Invalid Word object field character.",null,null)
B.jg=new A.c("Invalid Word indirect properties.",null,null)
B.jh=new A.c("Invalid OfficeArt end segment.",null,null)
B.ji=new A.c("Invalid compound-file directory",null,null)
B.jj=new A.c("Cannot delete a selected metafile object.",null,null)
B.bl=new A.c("Word drawing anchors exceed their limit.",null,null)
B.jk=new A.c("Duplicate OfficeArt shape identifier.",null,null)
B.jl=new A.c("Invalid OfficeArt BLIP store.",null,null)
B.jm=new A.c("Truncated Word conditional table style.",null,null)
B.jn=new A.c("Inconsistent compound allocation tables",null,null)
B.jo=new A.c("Invalid Word comment initials.",null,null)
B.jp=new A.c("Invalid or oversized EMF header.",null,null)
B.jq=new A.c("Invalid or oversized WMF header.",null,null)
B.jr=new A.c("Oversubscribed Huffman table",null,null)
B.js=new A.c("Word media references exceed the complexity limit.",null,null)
B.jt=new A.c("Invalid WordPerfect document offset.",null,null)
B.bm=new A.c("Word fields are nested too deeply.",null,null)
B.ju=new A.c("Invalid WMF record extent.",null,null)
B.jv=new A.c("Invalid OfficeArt move segment.",null,null)
B.jw=new A.c("Word has no text piece table.",null,null)
B.bn=new A.c("The WordDocument stream is missing.",null,null)
B.jx=new A.c("Invalid Word cell margin.",null,null)
B.jy=new A.c("Word preview has too many stories.",null,null)
B.jz=new A.c("Resolved Word tabs exceed the limit.",null,null)
B.bo=new A.c("Word paragraphs exceed the preview complexity limit.",null,null)
B.jA=new A.c("Invalid Word textbox content range.",null,null)
B.jB=new A.c("Word story reference ranges are incomplete.",null,null)
B.jC=new A.c("Invalid Word table style band size.",null,null)
B.jD=new A.c("Word stories exceed their reference bounds.",null,null)
B.jE=new A.c("Invalid Word cell margins.",null,null)
B.jF=new A.c("OfficeArt wrap distance cannot reference a BLIP.",null,null)
B.jG=new A.c("Invalid Word table wrapping distance.",null,null)
B.jH=new A.c("Unsupported pre-Word 97 numbering.",null,null)
B.jI=new A.c("OfficeArt path exceeds its vertices.",null,null)
B.jJ=new A.c("Unexpected Word user-variable data.",null,null)
B.jK=new A.c("Trailing Word list-instance data.",null,null)
B.jL=new A.c("Word table boundaries are not ordered.",null,null)
B.jM=new A.c("Metafile preview exceeds its output limit.",null,null)
B.jN=new A.c("Invalid Word vertical cell merge.",null,null)
B.jO=new A.c("Missing or cyclic Word table style.",null,null)
B.jP=new A.c("Conflicting OfficeArt textbox identifiers.",null,null)
B.jQ=new A.c("Invalid Word endnote placement.",null,null)
B.jR=new A.c("Word list label exceeds the size limit.",null,null)
B.jS=new A.c("Invalid WMF end record.",null,null)
B.bp=new A.c("The selected Word text table is missing.",null,null)
B.bq=new A.c("Invalid linked Word picture name.",null,null)
B.jT=new A.c("Metafile state stack exceeds its limit.",null,null)
B.jU=new A.c("Conflicting Word display-field revisions.",null,null)
B.jV=new A.c("Invalid Word tab deletion distance.",null,null)
B.jW=new A.c("Unsupported Word picture mapping mode.",null,null)
B.jX=new A.c("Metafile path exceeds its output limit.",null,null)
B.jY=new A.c("Invalid Word contextual text style.",null,null)
B.jZ=new A.c("OfficeArt record exceeds its referenced extent.",null,null)
B.k_=new A.c("Word sections exceed the preview complexity limit.",null,null)
B.k0=new A.c("Invalid OfficeArt group Boolean word.",null,null)
B.br=new A.c("Incomplete Word formatting bin.",null,null)
B.k1=new A.c("Word numbering has too many field ranges.",null,null)
B.k2=new A.c("Structural property in Word table style.",null,null)
B.k3=new A.c("Inconsistent metafile polygon point count.",null,null)
B.k4=new A.c("Duplicate Word field separator.",null,null)
B.k5=new A.c("Invalid Word symbol operand.",null,null)
B.k6=new A.c("OfficeArt line style cannot reference a BLIP.",null,null)
B.k7=new A.c("Word comments have no text story.",null,null)
B.k8=new A.c("Word reference positions are invalid.",null,null)
B.k9=new A.c("Word references exceed the complexity limit.",null,null)
B.ka=new A.c("Incomplete Word list definitions.",null,null)
B.kb=new A.c("Invalid Word list label level reference.",null,null)
B.kc=new A.c("Metafile exceeds its byte limit.",null,null)
B.kd=new A.c("Word fields exceed their limit.",null,null)
B.ke=new A.c("Word bookmark tables do not match.",null,null)
B.kg=new A.fi("unknown",!0,!0,!0)
B.bs=new A.fh(B.kg)
B.kf=new A.fi("element",!1,!1,!1)
B.kh=new A.fh(B.kf)
B.kl=new A.i4(null)
B.km=new A.i5(null)
B.kn=new A.i7(!1)
B.L=new A.bE(0,"left")
B.az=new A.bE(1,"center")
B.aA=new A.bE(2,"right")
B.aB=new A.bE(3,"justify")
B.U=new A.bE(4,"distribute")
B.V=new A.c3(0,"officeArt")
B.bu=new A.c3(1,"binaryData")
B.ko=new A.c3(2,"documentSignature")
B.bv=new A.c3(3,"vbaSignature")
B.kp=new A.c3(4,"unreferencedObjectStorage")
B.W=new A.ap(0,"top")
B.X=new A.ap(2,"bottom")
B.aE=new A.ap(4,"between")
B.bw=new A.ap(5,"bar")
B.kq=new A.bk("none",0,0,null,0,!1,!1)
B.kr=new A.bk("nil",0,0,null,0,!1,!1)
B.bx=new A.cz(0,"top")
B.by=new A.cz(1,"center")
B.bz=new A.c4(0,"lrTb")
B.kt=new A.c4(1,"tbRl")
B.ku=new A.c4(2,"btLr")
B.kv=new A.c4(3,"lrTbV")
B.kw=new A.c4(4,"tbRlV")
B.kx=new A.bl(2,0,"copts60")
B.ky=new A.bl(32,2,"copts")
B.kz=new A.bl(4,1,"copts80")
B.bA=new A.x(0,13,!0,10,"doNotExpandShiftReturn")
B.lx=new A.b7(0,"partialLegacyDop")
B.ly=new A.b7(1,"legacyExtendedBlockRecovered")
B.lz=new A.b7(2,"conflictingCopies")
B.lA=new A.b7(3,"ambiguousExtendedBlock")
B.lB=new A.b7(4,"unrecognizedExtension")
B.lC=new A.b7(5,"nonstandardFibExtension")
B.r={}
B.q3=new A.ac(B.r,[],A.K("ac<x,o>"))
B.q_=t([],u.lI)
B.oi=t([],u.id)
B.q4=new A.aL(B.r,0,A.K("aL<x>"))
B.lD=new A.fv(B.oi,null)
B.bB=new A.c5(0,"none")
B.Y=new A.cC("This Word document is encrypted. Open it in Word and save an unlocked copy.",null,null)
B.lH=new A.cC("This WordPerfect document is password-protected. Open it in WordPerfect and save an unprotected copy.",null,null)
B.aF=new A.av("Word 97\u20132003 document",0,"compound")
B.lI=new A.av("plain text",9,"text")
B.lJ=new A.av("Word web archive (MHTML)",4,"mhtml")
B.lK=new A.av("RTF document",1,"rtf")
B.lL=new A.av("ZIP package (.docx or .odt)",3,"zip")
B.lM=new A.av("PDF document",2,"pdf")
B.F=new A.av("Word for DOS / Word 1\u20132 document",7,"wordForDos")
B.lN=new A.av("Word XML document",6,"wordXml")
B.lO=new A.av("Office lock file (~$\u2026), not a document",10,"lockFile")
B.lP=new A.av("HTML document",5,"html")
B.lQ=new A.av("file containing only zero bytes",12,"zeroFilled")
B.lR=new A.av("empty file",11,"empty")
B.lS=new A.av("unrecognised file",13,"unknown")
B.Z=new A.av("WordPerfect document",8,"wordPerfect")
B.lT=new A.cD(0,"even")
B.bC=new A.cD(1,"normal")
B.bD=new A.cD(2,"first")
B.B=new A.b8(0,"png")
B.G=new A.b8(1,"jpeg")
B.H=new A.b8(2,"tiff")
B.I=new A.b8(3,"dib")
B.v=new A.b8(4,"emf")
B.w=new A.b8(5,"wmf")
B.lU=new A.b8(6,"pict")
B.a_=new A.b8(7,"unknown")
B.oj=t([],u.al)
B.ok=t([],u.b8)
B.ol=t([],u.ce)
B.om=t([],u.cb)
B.q0=t([],u.ja)
B.q1=t([],u.be)
B.q2=t([],u.k7)
B.m0=new A.fy(B.oj,B.ok,B.ol,B.om)
B.bE=new A.cH(0,"continuous")
B.bF=new A.a2(0,"bold")
B.bG=new A.a2(1,"italic")
B.bH=new A.a2(10,"fontSize")
B.bI=new A.a2(11,"color")
B.bJ=new A.a2(12,"highlight")
B.bK=new A.a2(13,"position")
B.bL=new A.a2(14,"spacing")
B.bM=new A.a2(2,"strike")
B.bN=new A.a2(3,"doubleStrike")
B.bO=new A.a2(4,"smallCaps")
B.bP=new A.a2(5,"allCaps")
B.bQ=new A.a2(6,"hidden")
B.bR=new A.a2(7,"underline")
B.bS=new A.a2(8,"verticalAlign")
B.bT=new A.a2(9,"kerning")
B.m7=new A.fB(!0,!1,!1)
B.aQ=t([],A.K("n<bq>"))
B.cK=new A.ac(B.r,[],A.K("ac<ap,bk>"))
B.m8=new A.fC(B.m7,0,null,B.L,0,0,0,0,0,null,!1,!1,!1,!1,null,null,B.aQ,B.cK,null)
B.bU=new A.ek(null,null,null,null,null,null)
B.me=new A.cJ("nil",null,null)
B.M=new A.aq(0,"header")
B.aG=new A.aq(1,"footer")
B.mi=new A.aq(2,"footnote")
B.mj=new A.aq(3,"endnote")
B.mk=new A.aq(4,"comment")
B.bV=new A.aq(5,"textbox")
B.aH=new A.aq(6,"headerTextbox")
B.bW=new A.bo(0,"left")
B.aI=new A.bp(0,"none")
B.a0=new A.aG(0,"top")
B.a1=new A.aG(1,"left")
B.a2=new A.aG(2,"bottom")
B.a3=new A.aG(3,"right")
B.a4=new A.aG(4,"insideH")
B.a5=new A.aG(5,"insideV")
B.c_=new A.aG(6,"tl2br")
B.c0=new A.aG(7,"tr2bl")
B.E=new A.ac(B.r,[],A.K("ac<aG,bk>"))
B.aC=new A.ap(1,"left")
B.aD=new A.ap(3,"right")
B.oI=new A.aB([B.W,0,B.aC,108,B.X,0,B.aD,108],A.K("aB<ap,e?>"))
B.my=new A.aw(null,B.E,null,null,null,null,null,null,B.oI)
B.y=new A.ac(B.r,[],A.K("ac<ap,e?>"))
B.x=new A.aw(null,B.E,null,null,null,null,null,null,B.y)
B.c1=new A.ad(0,"firstRow")
B.c2=new A.ad(1,"lastRow")
B.c3=new A.ad(10,"seCell")
B.c4=new A.ad(11,"swCell")
B.c5=new A.ad(2,"firstCol")
B.c6=new A.ad(3,"lastCol")
B.c7=new A.ad(4,"band1Vert")
B.c8=new A.ad(5,"band2Vert")
B.c9=new A.ad(6,"band1Horz")
B.ca=new A.ad(7,"band2Horz")
B.cb=new A.ad(8,"neCell")
B.cc=new A.ad(9,"nwCell")
B.cd=new A.cb(3,"twips")
B.ce=new A.bs(0,"structureNotRecovered")
B.a6=new A.bs(1,"mainTextOnly")
B.a7=new A.bs(2,"embeddedStoriesOmitted")
B.nl=new A.bs(3,"unmappedCharacters")
B.cf=new A.bs(4,"objectsOmitted")
B.nm=new A.cd(0,"structured")
B.nn=new A.cd(1,"pieceTable")
B.no=new A.cd(2,"damagedContainer")
B.cg=new A.cd(3,"earlyWord")
B.np=new A.cd(4,"wordPerfect")
B.ch=new A.dA(B.F,"This early Word variant is not supported. Save it as DOCX.",null,null)
B.nq=new A.dA(B.Z,"Only WordPerfect 5.x documents are supported. Save it as DOCX or RTF.",null,null)
B.nr=new A.dA(B.F,"This fast-saved Word 1.x/2.x document is not supported. Open it in Word and save it again.",null,null)
B.ns=new A.bt(0,0,1,1)
B.ci=new A.dB(0,"baseline")
B.cj=new A.dB(1,"superscript")
B.ck=new A.dB(2,"subscript")
B.i=new A.Q(0,"unsupportedFormatting")
B.aJ=new A.Q(1,"numberingNotReconstructed")
B.cl=new A.Q(10,"textboxesOmitted")
B.nt=new A.Q(11,"macrosOmitted")
B.o=new A.Q(12,"revisionMetadataIncomplete")
B.cm=new A.Q(13,"recoveredTableStoryBoundary")
B.nu=new A.Q(14,"recoveredEmptySection")
B.nv=new A.Q(15,"recoveredTextboxChainLength")
B.aK=new A.Q(16,"recoveredNonconformingProperties")
B.nw=new A.Q(17,"terminalMarkFormattingUnavailable")
B.nx=new A.Q(18,"recoveredGlobalTextboxSentinel")
B.ny=new A.Q(19,"recoveredHeaderTextboxAlias")
B.nz=new A.Q(20,"recoveredHeaderTextboxShapeAlias")
B.nA=new A.Q(21,"recoveredFieldFlags")
B.aL=new A.Q(22,"recoveredMissingStyle")
B.nB=new A.Q(23,"unsupportedNoteNumberFormat")
B.cn=new A.Q(24,"recoveredSharedHeaderTextbox")
B.nC=new A.Q(25,"recoveredLegacyDiagonalBorder")
B.nD=new A.Q(26,"recoveredUnpositionedTextbox")
B.nE=new A.Q(3,"fieldsUseStoredResults")
B.co=new A.Q(4,"imagesOmitted")
B.aM=new A.Q(5,"floatingObjectsOmitted")
B.nF=new A.Q(7,"notesOmitted")
B.cp=new A.Q(8,"commentsOmitted")
B.nG=new A.Q(9,"bookmarksOmitted")
B.nH=t(["decimal","upperRoman","lowerRoman","upperLetter","lowerLetter"],u.s)
B.nI=t([155,165,33,0],u.t)
B.nJ=t([156,165,33,0],u.t)
B.nK=t([0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0],u.t)
B.nL=t([219,165,45,0],u.t)
B.nM=t([255,87,80,67],u.t)
B.nN=t([0,1,2,3,4,5,6,7,8,10,12,14,16,20,24,28,32,40,48,56,64,80,96,112,128,160,192,224,0],u.t)
B.nO=t([0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,2,3,7],u.t)
B.nP=t([B.bF,B.bG,B.bM,B.bN,B.bO,B.bP,B.bQ,B.bR,B.bS,B.bT,B.bH,B.bI,B.bJ,B.bK,B.bL],A.K("n<a2>"))
B.nQ=t([49,190,0,0],u.t)
B.nR=t([50,190,0,0],u.t)
B.nS=t([13837,13413,37902,37903,37904,37905,37918,37919],u.t)
B.nT=t([80,75,3,4],u.t)
B.cq=t(["decimal","upperRoman","lowerRoman","upperLetter","lowerLetter","ordinal","cardinalText","ordinalText","hex","chicago","ideographDigital","japaneseCounting","aiueo","iroha","decimalFullWidth","decimalHalfWidth","japaneseLegal","japaneseDigitalTenThousand","decimalEnclosedCircle","decimalFullWidth2","aiueoFullWidth","irohaFullWidth","decimalZero","bullet","ganada","chosung","decimalEnclosedFullstop","decimalEnclosedParen","decimalEnclosedCircleChinese","ideographEnclosedCircle","ideographTraditional","ideographZodiac","ideographZodiacTraditional","taiwaneseCounting","ideographLegalTraditional","taiwaneseCountingThousand","taiwaneseDigital","chineseCounting","chineseLegalSimplified","chineseCountingThousand","decimal","koreanDigital","koreanCounting","koreanLegal","koreanDigital2","hebrew1","arabicAlpha","hebrew2","arabicAbjad","hindiVowels","hindiConsonants","hindiNumbers","hindiCounting","thaiLetters","thaiNumbers","thaiCounting","vietnameseCounting","numberInDash","russianLower","russianUpper"],u.s)
B.nU=t([0,1,2,3,4,6,8,12,16,24,32,48,64,96,128,192,256,384,512,768,1024,1536,2048,3072,4096,6144,8192,12288,16384,24576],u.t)
B.cr=t(["Normal","heading 1","heading 2","heading 3","heading 4","heading 5","heading 6","heading 7","heading 8","heading 9","index 1","index 2","index 3","index 4","index 5","index 6","index 7","index 8","index 9","toc 1","toc 2","toc 3","toc 4","toc 5","toc 6","toc 7","toc 8","toc 9","Normal Indent","footnote text","annotation text","header","footer","index heading","caption","table of figures","envelope address","envelope return","footnote reference","annotation reference","line number","page number","endnote reference","endnote text","table of authorities","macro","toa heading","List","List Bullet","List Number","List 2","List 3","List 4","List 5","List Bullet 2","List Bullet 3","List Bullet 4","List Bullet 5","List Number 2","List Number 3","List Number 4","List Number 5","Title","Closing","Signature","Default Paragraph Font","Body Text","Body Text Indent","List Continue","List Continue 2","List Continue 3","List Continue 4","List Continue 5","Message Header","Subtitle","Salutation","Date","Body Text First Indent","Body Text First Indent 2","Note Heading","Body Text 2","Body Text 3","Body Text Indent 2","Body Text Indent 3","Block Text","Hyperlink","FollowedHyperlink","Strong","Emphasis","Document Map","Plain Text"],u.s)
B.mt=new A.bp(1,"dot")
B.mu=new A.bp(2,"hyphen")
B.mv=new A.bp(3,"underscore")
B.mw=new A.bp(4,"heavy")
B.mx=new A.bp(5,"middleDot")
B.cs=t([B.aI,B.mt,B.mu,B.mv,B.mw,B.mx],A.K("n<bp>"))
B.nV=t([0,1,2,3,4,4,5,5,6,6,6,6,7,7,7,7,8,8,8,8,8,8,8,8,9,9,9,9,9,9,9,9,10,10,10,10,10,10,10,10,10,10,10,10,10,10,10,10,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,12,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,13,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,14,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,0,0,16,17,18,18,19,19,20,20,20,20,21,21,21,21,22,22,22,22,22,22,22,22,23,23,23,23,23,23,23,23,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,28,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29,29],u.t)
B.nW=t([0,1,2,3,4,5,6,7,8,8,9,9,10,10,11,11,12,12,12,12,13,13,13,13,14,14,14,14,15,15,15,15,16,16,16,16,16,16,16,16,17,17,17,17,17,17,17,17,18,18,18,18,18,18,18,18,19,19,19,19,19,19,19,19,20,20,20,20,20,20,20,20,20,20,20,20,20,20,20,20,21,21,21,21,21,21,21,21,21,21,21,21,21,21,21,21,22,22,22,22,22,22,22,22,22,22,22,22,22,22,22,22,23,23,23,23,23,23,23,23,23,23,23,23,23,23,23,23,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,24,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,25,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,27,28],u.t)
B.aN=t([0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13],u.t)
B.mS=new A.O(0,"alignment")
B.mT=new A.O(1,"leftIndent")
B.n3=new A.O(2,"rightIndent")
B.nb=new A.O(3,"firstIndent")
B.nc=new A.O(4,"before")
B.nd=new A.O(5,"after")
B.ne=new A.O(6,"lineSpacing")
B.nf=new A.O(7,"keepNext")
B.ng=new A.O(8,"keepTogether")
B.nh=new A.O(9,"pageBreakBefore")
B.mU=new A.O(10,"tabs")
B.mV=new A.O(11,"borders")
B.mW=new A.O(12,"shading")
B.mX=new A.O(13,"outline")
B.mY=new A.O(14,"widowControl")
B.mZ=new A.O(15,"suppressAutoHyphens")
B.n_=new A.O(16,"suppressLineNumbers")
B.n0=new A.O(17,"contextualSpacing")
B.n1=new A.O(18,"mirrorIndents")
B.n2=new A.O(19,"rightToLeft")
B.n4=new A.O(20,"spaceBeforeAuto")
B.n5=new A.O(21,"spaceAfterAuto")
B.n6=new A.O(22,"kinsoku")
B.n7=new A.O(23,"wordWrap")
B.n8=new A.O(24,"overflowPunctuation")
B.n9=new A.O(25,"autoSpaceEastAsianLatin")
B.na=new A.O(26,"autoSpaceEastAsianNumbers")
B.nX=t([B.mS,B.mT,B.n3,B.nb,B.nc,B.nd,B.ne,B.nf,B.ng,B.nh,B.mU,B.mV,B.mW,B.mX,B.mY,B.mZ,B.n_,B.n0,B.n1,B.n2,B.n4,B.n5,B.n6,B.n7,B.n8,B.n9,B.na],A.K("n<O>"))
B.aO=t([B.W,B.aC,B.X,B.aD,B.aE,B.bw],u.b0)
B.ct=t([1,0,0,1,0,0],u.x)
B.bY=new A.cK(1,"margin")
B.bZ=new A.cK(2,"page")
B.bX=new A.cK(0,"text")
B.nY=t([B.bY,B.bZ,B.bX],u.ff)
B.nZ=t([12,8,140,8,76,8,204,8,44,8,172,8,108,8,236,8,28,8,156,8,92,8,220,8,60,8,188,8,124,8,252,8,2,8,130,8,66,8,194,8,34,8,162,8,98,8,226,8,18,8,146,8,82,8,210,8,50,8,178,8,114,8,242,8,10,8,138,8,74,8,202,8,42,8,170,8,106,8,234,8,26,8,154,8,90,8,218,8,58,8,186,8,122,8,250,8,6,8,134,8,70,8,198,8,38,8,166,8,102,8,230,8,22,8,150,8,86,8,214,8,54,8,182,8,118,8,246,8,14,8,142,8,78,8,206,8,46,8,174,8,110,8,238,8,30,8,158,8,94,8,222,8,62,8,190,8,126,8,254,8,1,8,129,8,65,8,193,8,33,8,161,8,97,8,225,8,17,8,145,8,81,8,209,8,49,8,177,8,113,8,241,8,9,8,137,8,73,8,201,8,41,8,169,8,105,8,233,8,25,8,153,8,89,8,217,8,57,8,185,8,121,8,249,8,5,8,133,8,69,8,197,8,37,8,165,8,101,8,229,8,21,8,149,8,85,8,213,8,53,8,181,8,117,8,245,8,13,8,141,8,77,8,205,8,45,8,173,8,109,8,237,8,29,8,157,8,93,8,221,8,61,8,189,8,125,8,253,8,19,9,275,9,147,9,403,9,83,9,339,9,211,9,467,9,51,9,307,9,179,9,435,9,115,9,371,9,243,9,499,9,11,9,267,9,139,9,395,9,75,9,331,9,203,9,459,9,43,9,299,9,171,9,427,9,107,9,363,9,235,9,491,9,27,9,283,9,155,9,411,9,91,9,347,9,219,9,475,9,59,9,315,9,187,9,443,9,123,9,379,9,251,9,507,9,7,9,263,9,135,9,391,9,71,9,327,9,199,9,455,9,39,9,295,9,167,9,423,9,103,9,359,9,231,9,487,9,23,9,279,9,151,9,407,9,87,9,343,9,215,9,471,9,55,9,311,9,183,9,439,9,119,9,375,9,247,9,503,9,15,9,271,9,143,9,399,9,79,9,335,9,207,9,463,9,47,9,303,9,175,9,431,9,111,9,367,9,239,9,495,9,31,9,287,9,159,9,415,9,95,9,351,9,223,9,479,9,63,9,319,9,191,9,447,9,127,9,383,9,255,9,511,9,0,7,64,7,32,7,96,7,16,7,80,7,48,7,112,7,8,7,72,7,40,7,104,7,24,7,88,7,56,7,120,7,4,7,68,7,36,7,100,7,20,7,84,7,52,7,116,7,3,8,131,8,67,8,195,8,35,8,163,8,99,8,227,8],u.t)
B.cu=t([18,17,19,48,57,59],u.t)
B.o_=t([0,5,16,5,8,5,24,5,4,5,20,5,12,5,28,5,2,5,18,5,10,5,26,5,6,5,22,5,14,5,30,5,1,5,17,5,9,5,25,5,5,5,21,5,13,5,29,5,3,5,19,5,11,5,27,5,7,5,23,5],u.t)
B.a8=t([B.c1,B.c2,B.c5,B.c6,B.c7,B.c8,B.c9,B.ca,B.cb,B.cc,B.c3,B.c4],u.f8)
B.m9=new A.bH(0,"continuous")
B.ma=new A.bH(1,"newColumn")
B.mb=new A.bH(2,"newPage")
B.mc=new A.bH(3,"evenPage")
B.md=new A.bH(4,"oddPage")
B.o0=t([B.m9,B.ma,B.mb,B.mc,B.md],A.K("n<bH>"))
B.o1=t([B.bX,B.bY,B.bZ],u.ff)
B.ks=new A.cz(2,"bottom")
B.a9=t([B.bx,B.by,B.ks],A.K("n<cz>"))
B.N=t([208,207,17,224,161,177,26,225],u.t)
B.aP=t([B.a0,B.a1,B.a2,B.a3,B.a4,B.a5,B.c_,B.c0],A.K("n<aG>"))
B.cv=t([16,18,17,19,48,57,59],u.t)
B.o2=t([B.W,B.aC,B.X,B.aD],u.b0)
B.O=t([null,"000000","0000FF","00FFFF","00FF00","FF00FF","FF0000","FFFF00","FFFFFF","000080","008080","008000","800080","800000","808000","808080","C0C0C0"],A.K("n<p?>"))
B.lY=new A.cG(0,"tab")
B.lZ=new A.cG(1,"space")
B.m_=new A.cG(2,"nothing")
B.cw=t([B.lY,B.lZ,B.m_],A.K("n<cG>"))
B.lE=new A.c5(1,"linesAndChars")
B.lF=new A.c5(2,"lines")
B.lG=new A.c5(3,"snapToChars")
B.cx=t([B.bB,B.lE,B.lF,B.lG],A.K("n<c5>"))
B.m1=new A.cH(1,"eachSect")
B.m2=new A.cH(2,"eachPage")
B.cy=t([B.bE,B.m1,B.m2],A.K("n<cH>"))
B.o3=t([52,26,124,147,29,21,16,70,156,166,168,204,155,219,93,131],u.t)
B.of=t([],u.j)
B.cB=t([],u.Y)
B.oo=t([],u.bP)
B.op=t([],u.lO)
B.oq=t([],u.dc)
B.or=t([],u.pl)
B.oc=t([],u.ey)
B.os=t([],u.no)
B.ot=t([],u.m7)
B.og=t([],u.mk)
B.oh=t([],u.nN)
B.cA=t([],u.j0)
B.od=t([],A.K("n<ei>"))
B.o9=t([],u.oL)
B.cz=t([],u.iK)
B.o6=t([],u.l)
B.oa=t([],u.h)
B.o7=t([],u.gc)
B.o5=t([],u.D)
B.o8=t([],u.iC)
B.P=t([],A.K("n<Q>"))
B.oe=t([],u.e6)
B.n=t([],u.G)
B.aa=t([],u.t)
B.ob=t([],u.mO)
B.mz=new A.Z(0,"bold")
B.mA=new A.Z(1,"italic")
B.mK=new A.Z(2,"underline")
B.mL=new A.Z(3,"strike")
B.mM=new A.Z(4,"doubleStrike")
B.mN=new A.Z(5,"smallCaps")
B.mO=new A.Z(6,"allCaps")
B.mP=new A.Z(7,"hidden")
B.mQ=new A.Z(8,"fontIndex")
B.mR=new A.Z(9,"eastAsianFontIndex")
B.mB=new A.Z(10,"nonAsciiFontIndex")
B.mC=new A.Z(11,"complexScriptFontIndex")
B.mD=new A.Z(12,"fontSize")
B.mE=new A.Z(13,"color")
B.mF=new A.Z(14,"highlight")
B.mG=new A.Z(15,"verticalAlign")
B.mH=new A.Z(16,"position")
B.mI=new A.Z(17,"spacing")
B.mJ=new A.Z(18,"kerning")
B.cC=t([B.mz,B.mA,B.mK,B.mL,B.mM,B.mN,B.mO,B.mP,B.mQ,B.mR,B.mB,B.mC,B.mD,B.mE,B.mF,B.mG,B.mH,B.mI,B.mJ],A.K("n<Z>"))
B.ou=t([5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5],u.t)
B.ml=new A.aq(7,"footnoteSeparator")
B.mm=new A.aq(8,"footnoteContinuationSeparator")
B.mn=new A.aq(9,"footnoteContinuationNotice")
B.mf=new A.aq(10,"endnoteSeparator")
B.mg=new A.aq(11,"endnoteContinuationSeparator")
B.mh=new A.aq(12,"endnoteContinuationNotice")
B.ov=t([B.ml,B.mm,B.mn,B.mf,B.mg,B.mh],A.K("n<aq>"))
B.lV=new A.cF(0,"newPage")
B.lW=new A.cF(1,"newSection")
B.lX=new A.cF(2,"continuous")
B.ow=t([B.lV,B.lW,B.lX],A.K("n<cF>"))
B.ox=t(["tableCantSplit","tableCantSplit90","rowHeader","tableAlignment","tablePhysicalAlignment","tableMargins","tableBorders"],u.s)
B.p=t([0,1996959894,3993919788,2567524794,124634137,1886057615,3915621685,2657392035,249268274,2044508324,3772115230,2547177864,162941995,2125561021,3887607047,2428444049,498536548,1789927666,4089016648,2227061214,450548861,1843258603,4107580753,2211677639,325883990,1684777152,4251122042,2321926636,335633487,1661365465,4195302755,2366115317,997073096,1281953886,3579855332,2724688242,1006888145,1258607687,3524101629,2768942443,901097722,1119000684,3686517206,2898065728,853044451,1172266101,3705015759,2882616665,651767980,1373503546,3369554304,3218104598,565507253,1454621731,3485111705,3099436303,671266974,1594198024,3322730930,2970347812,795835527,1483230225,3244367275,3060149565,1994146192,31158534,2563907772,4023717930,1907459465,112637215,2680153253,3904427059,2013776290,251722036,2517215374,3775830040,2137656763,141376813,2439277719,3865271297,1802195444,476864866,2238001368,4066508878,1812370925,453092731,2181625025,4111451223,1706088902,314042704,2344532202,4240017532,1658658271,366619977,2362670323,4224994405,1303535960,984961486,2747007092,3569037538,1256170817,1037604311,2765210733,3554079995,1131014506,879679996,2909243462,3663771856,1141124467,855842277,2852801631,3708648649,1342533948,654459306,3188396048,3373015174,1466479909,544179635,3110523913,3462522015,1591671054,702138776,2966460450,3352799412,1504918807,783551873,3082640443,3233442989,3988292384,2596254646,62317068,1957810842,3939845945,2647816111,81470997,1943803523,3814918930,2489596804,225274430,2053790376,3826175755,2466906013,167816743,2097651377,4027552580,2265490386,503444072,1762050814,4150417245,2154129355,426522225,1852507879,4275313526,2312317920,282753626,1742555852,4189708143,2394877945,397917763,1622183637,3604390888,2714866558,953729732,1340076626,3518719985,2797360999,1068828381,1219638859,3624741850,2936675148,906185462,1090812512,3747672003,2825379669,829329135,1181335161,3412177804,3160834842,628085408,1382605366,3423369109,3138078467,570562233,1426400815,3317316542,2998733608,733239954,1555261956,3268935591,3050360625,752459403,1541320221,2607071920,3965973030,1969922972,40735498,2617837225,3943577151,1913087877,83908371,2512341634,3803740692,2075208622,213261112,2463272603,3855990285,2094854071,198958881,2262029012,4057260610,1759359992,534414190,2176718541,4139329115,1873836001,414664567,2282248934,4279200368,1711684554,285281116,2405801727,4167216745,1634467795,376229701,2685067896,3608007406,1308918612,956543938,2808555105,3495958263,1231636301,1047427035,2932959818,3654703836,1088359270,936918e3,2847714899,3736837829,1202900863,817233897,3183342108,3401237130,1404277552,615818150,3134207493,3453421203,1423857449,601450431,3009837614,3294710456,1567103746,711928724,3020668471,3272380065,1510334235,755167117],u.t)
B.cD=t([16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15],u.t)
B.Q=t([B.L,B.az,B.aA,B.aB,B.U],A.K("n<bE>"))
B.cE=t([137,80,78,71,13,10,26,10],u.t)
B.cF=t([3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258],u.t)
B.oy=t([1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577],u.t)
B.m3=new A.c8(0,"top")
B.m4=new A.c8(1,"center")
B.m5=new A.c8(2,"both")
B.m6=new A.c8(3,"bottom")
B.oz=t([B.m3,B.m4,B.m5,B.m6],A.K("n<c8>"))
B.oA=t([13837,37902,37903,37904,37905,37918,37919],u.t)
B.ni=new A.cb(0,"nil")
B.nj=new A.cb(1,"auto")
B.nk=new A.cb(2,"percent")
B.cG=t([B.ni,B.nj,B.nk,B.cd],A.K("n<cb>"))
B.oT=new A.v(1000,"M")
B.p2=new A.v(900,"CM")
B.p_=new A.v(500,"D")
B.oX=new A.v(400,"CD")
B.oU=new A.v(100,"C")
B.p3=new A.v(90,"XC")
B.p0=new A.v(50,"L")
B.oY=new A.v(40,"XL")
B.oV=new A.v(10,"X")
B.p4=new A.v(9,"IX")
B.p1=new A.v(5,"V")
B.oZ=new A.v(4,"IV")
B.oW=new A.v(1,"I")
B.oB=t([B.oT,B.p2,B.p_,B.oX,B.oU,B.p3,B.p0,B.oY,B.oV,B.p4,B.p1,B.oZ,B.oW],A.K("n<+(e,p)>"))
B.oC=t([8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,8,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,8,8,8,8,8,8,8,8],u.t)
B.cH=t([0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0,0,0],u.t)
B.kW=new A.x(0,8,!1,0,"useSingleBorderforContiguousCells")
B.kL=new A.x(0,30,!1,1,"wpJustification")
B.lf=new A.x(0,0,!1,2,"noTabHangInd")
B.l2=new A.x(0,19,!1,3,"noLeading")
B.kJ=new A.x(0,20,!0,4,"spaceForUL")
B.kC=new A.x(0,5,!1,5,"noColumnBalance")
B.l1=new A.x(0,15,!0,6,"balanceSingleByteDoubleByteWidth")
B.le=new A.x(0,27,!1,7,"noExtraLineSpacing")
B.kO=new A.x(0,12,!0,8,"doNotLeaveBackslashAlone")
B.kK=new A.x(0,14,!0,9,"ulTrailSpace")
B.kH=new A.x(0,17,!1,11,"spacingInWholePoints")
B.lk=new A.x(0,25,!1,12,"lineWrapLikeWord6")
B.kG=new A.x(0,18,!1,13,"printBodyTextBeforeHeader")
B.l9=new A.x(0,29,!1,14,"wpSpaceWidth")
B.ld=new A.x(0,10,!1,15,"showBreaksInFrames")
B.lh=new A.x(0,24,!1,16,"subFontBySize")
B.kD=new A.x(0,28,!1,17,"suppressBottomSpacing")
B.kF=new A.x(0,7,!1,18,"suppressTopSpacing")
B.ln=new A.x(0,16,!1,19,"suppressSpacingAtTopOfPage")
B.lp=new A.x(0,22,!1,20,"suppressTopSpacingWP")
B.kT=new A.x(0,2,!1,21,"suppressSpBfAfterPgBrk")
B.lv=new A.x(0,11,!1,22,"swapBordersFacingPages")
B.lr=new A.x(0,23,!1,23,"truncateFontHeightsLikeWP6")
B.lb=new A.x(0,21,!1,24,"mwSmallCaps")
B.lt=new A.x(0,31,!1,25,"usePrinterMetrics")
B.kX=new A.x(0,26,!1,26,"doNotSuppressParagraphBorders")
B.li=new A.x(0,3,!1,27,"wrapTrailSpaces")
B.l3=new A.x(1,1,!1,28,"footnoteLayoutLikeWW8")
B.l8=new A.x(1,0,!1,29,"shapeLayoutLikeWW8")
B.kU=new A.x(1,6,!1,30,"alignTablesRowByRow")
B.l4=new A.x(1,4,!1,31,"forgetLastTabAlignment")
B.l6=new A.x(1,3,!0,32,"adjustLineHeightInTable")
B.kZ=new A.x(1,5,!1,33,"autoSpaceLikeWord95")
B.lj=new A.x(0,1,!1,34,"noSpaceRaiseLower")
B.ls=new A.x(1,2,!1,35,"doNotUseHTMLParagraphAutoSpacing")
B.kR=new A.x(1,7,!1,36,"layoutRawTableWidth")
B.lo=new A.x(1,8,!1,37,"layoutTableRowsApart")
B.kB=new A.x(1,9,!1,38,"useWord97LineBreakRules")
B.l7=new A.x(1,10,!1,39,"doNotBreakWrappedTables")
B.kN=new A.x(1,11,!1,40,"doNotSnapToGridInCell")
B.lu=new A.x(1,13,!1,41,"applyBreakingRules")
B.kS=new A.x(1,14,!1,42,"doNotWrapTextWithPunct")
B.kY=new A.x(1,15,!1,43,"doNotUseEastAsianBreakRules")
B.kI=new A.x(1,16,!1,44,"useWord2002TableStyleRules")
B.l_=new A.x(1,17,!1,45,"growAutofit")
B.kM=new A.x(1,18,!1,46,"useNormalStyleForList")
B.ll=new A.x(1,19,!1,47,"doNotUseIndentAsNumberingTabStop")
B.lc=new A.x(1,20,!1,48,"useAltKinsokuLineBreakRules")
B.l5=new A.x(1,21,!1,49,"allowSpaceOfSameStyleInTable")
B.la=new A.x(1,22,!1,50,"doNotSuppressIndentation")
B.l0=new A.x(1,23,!1,51,"doNotAutofitConstrainedTables")
B.lq=new A.x(1,24,!1,52,"autofitToFirstFixedWidthCell")
B.kP=new A.x(1,25,!1,53,"underlineTabInNumList")
B.lm=new A.x(1,26,!1,54,"displayHangulFixedWidth")
B.lw=new A.x(1,27,!1,55,"splitPgBreakAndParaMark")
B.kQ=new A.x(1,28,!1,56,"doNotVertAlignCellWithSp")
B.kE=new A.x(1,29,!1,57,"doNotBreakConstrainedForcedTable")
B.kA=new A.x(1,30,!1,58,"doNotVertAlignInTxbx")
B.lg=new A.x(1,31,!1,59,"useAnsiKerningPairs")
B.kV=new A.x(2,0,!1,60,"cachedColBalance")
B.oD=t([B.kW,B.kL,B.lf,B.l2,B.kJ,B.kC,B.l1,B.le,B.kO,B.kK,B.bA,B.kH,B.lk,B.kG,B.l9,B.ld,B.lh,B.kD,B.kF,B.ln,B.lp,B.kT,B.lv,B.lr,B.lb,B.lt,B.kX,B.li,B.l3,B.l8,B.kU,B.l4,B.l6,B.kZ,B.lj,B.ls,B.kR,B.lo,B.kB,B.l7,B.kN,B.lu,B.kS,B.kY,B.kI,B.l_,B.kM,B.ll,B.lc,B.l5,B.la,B.l0,B.lq,B.kP,B.lm,B.lw,B.kQ,B.kE,B.kA,B.lg,B.kV],A.K("n<x>"))
B.mo=new A.bo(1,"center")
B.mp=new A.bo(2,"right")
B.mq=new A.bo(3,"decimal")
B.mr=new A.bo(4,"bar")
B.ms=new A.bo(5,"list")
B.cI=t([B.bW,B.mo,B.mp,B.mq,B.mr,B.ms],A.K("n<bo>"))
B.oE=t([B.ce,B.a6],u.D)
B.aR=new A.aB([128,8364,130,8218,131,402,132,8222,133,8230,134,8224,135,8225,136,710,137,8240,138,352,139,8249,140,338,145,8216,146,8217,147,8220,148,8221,149,8226,150,8211,151,8212,152,732,153,8482,154,353,155,8250,156,339,159,376],u.E)
B.cJ=new A.aB([2048,"deleted",2049,"inserted",2101,"bold",2102,"italic",2103,"strike",2106,"smallCaps",2107,"allCaps",2108,"hidden",10835,"doubleStrike",2133,"special"],u.v)
B.oF=new A.aB([4,9730,5,9219,7,9221,8,9222,9,9223,10,9224,12,9738,13,9328,14,9228,15,9329,24,9238,25,9239,29,9755,37,9251,44,9258,50,9264,51,9265,53,9267,54,9268,55,9269,56,9270,57,9271,58,9272,65,2048,66,2049,67,2050,71,2054,75,2058,77,10764,78,2136,79,10329,80,2065,81,2072,83,10803,85,2101,86,2102,87,2103,88,2104,89,2105,90,2106,91,2107,92,2108,94,10814,98,10818,104,10824,115,10835,116,2132,117,2133,118,2134,120,9792,126,9283],u.E)
B.oG=new A.aB([0,"none",1,"single",3,"double",5,"single",6,"dotted",7,"dashed",8,"dotDash",9,"dotDotDash",10,"triple",11,"thinThickSmallGap",12,"thickThinSmallGap",13,"thinThickThinSmallGap",14,"thinThickMediumGap",15,"thickThinMediumGap",16,"thinThickThinMediumGap",17,"thinThickLargeGap",18,"thickThinLargeGap",19,"thinThickThinLargeGap",20,"wave",21,"doubleWave",22,"dashSmallGap",23,"dashDotStroked",24,"threeDEmboss",25,"threeDEngrave",26,"outset",27,"inset"],u.v)
B.oH=new A.aB([0,"none",1,"single",2,"words",3,"double",4,"dotted",6,"thick",7,"dash",9,"dotDash",10,"dotDotDash",11,"wave",20,"dottedHeavy",23,"dashedHeavy",25,"dashDotHeavy",26,"dashDotDotHeavy",27,"wavyHeavy",39,"dashLong",43,"wavyDouble",55,"dashLongHeavy"],u.v)
B.oJ=new A.aB([192,4,193,9,194,11,195,3,196,3,197,5,198,6,199,7],u.E)
B.q=new A.ac(B.r,[],A.K("ac<p,G?>"))
B.oK=new A.ac(B.r,[],A.K("ac<e,bB>"))
B.aS=new A.ac(B.r,[],A.K("ac<e,e>"))
B.oL=new A.ac(B.r,[],A.K("ac<e,+(e,e)>"))
B.oM=new A.aB([0,"clear",1,"solid",2,"pct5",3,"pct10",4,"pct20",5,"pct25",6,"pct30",7,"pct40",8,"pct50",9,"pct60",10,"pct70",11,"pct75",12,"pct80",13,"pct90",14,"horzStripe",15,"vertStripe",16,"reverseDiagStripe",17,"diagStripe",18,"horzCross",19,"diagCross",20,"thinHorzStripe",21,"thinVertStripe",22,"thinReverseDiagStripe",23,"thinDiagStripe",24,"thinHorzCross",25,"thinDiagCross",37,"pct12",38,"pct15",43,"pct35",44,"pct37",46,"pct45",49,"pct55",51,"pct62",52,"pct65",57,"pct85",58,"pct87",60,"pct95",65535,"nil"],u.v)
B.cL=new A.aB([9228,"suppressLineNumbers",9258,"suppressAutoHyphens",9265,"widowControl",9267,"kinsoku",9268,"wordWrap",9269,"overflowPunctuation",9271,"autoSpaceEastAsianLatin",9272,"autoSpaceEastAsianNumbers",9281,"rightToLeft",9307,"spaceBeforeAuto",9308,"spaceAfterAuto",9325,"contextualSpacing",9328,"mirrorIndents"],u.v)
B.ab=new A.aB([130,8218,131,402,132,8222,133,8230,134,8224,135,8225,136,710,137,8240,138,352,139,8249,140,338,145,8216,146,8217,147,8220,148,8221,149,8226,150,8211,151,8212,152,732,153,8482,154,353,155,8250,156,339,159,376],u.E)
B.cN=new A.v(0,0)
B.p5=new A.F([690,694],u.R)
B.ad=new A.F([1,2],u.R)
B.p6=new A.F([17920,50689,9730,9238,9239,26185,26186,9291,9292,26181,26182,25707],u.R)
B.p7=new A.F([null,0,7],A.K("F<e?>"))
B.p8=new A.F([0,7],u.R)
B.p9=new A.F([8,9,15,19],u.R)
B.oS={dashSmallGap:0,dotDash:1,dotDotDash:2}
B.pa=new A.aL(B.oS,3,u.M)
B.pb=new A.F([1,2,3,4,5,6,7,8,9,10,11,12,13,14,17,18,19,20,21,22,24,25,27,29,30,33,34,35,36,37,38,39,40,42,43,44,45,46,47,54,55,57,59,60,61,62,64,67,68,70,75,81,82,84,85,86,87,88,89,90,91],u.R)
B.pc=new A.F([0,1,2,3,4,6],u.R)
B.oQ={Sign:0,SigAgile:1,SigV3:2}
B.pd=new A.aL(B.oQ,3,u.M)
B.pe=new A.F([534,535],u.R)
B.pf=new A.F([259,524],u.R)
B.pg=new A.F([null,"single","double","dotted","dash","wave"],A.K("F<p?>"))
B.oP={thick:0,dottedHeavy:1,dashedHeavy:2,dashDotHeavy:3,dashDotDotHeavy:4,wavyHeavy:5,dashLongHeavy:6}
B.ph=new A.aL(B.oP,7,u.M)
B.pi=new A.F([0,32],u.R)
B.pj=new A.F([15,37,38],u.R)
B.oO={dotDash:0,dotDotDash:1,dashSmallGap:2}
B.pk=new A.aL(B.oO,3,u.M)
B.pl=new A.F([37895,13315,13414,13316,13928,54887],u.R)
B.ae=new A.F([900,901,902,903],u.R)
B.pm=new A.F([105,106,110],u.R)
B.cO=new A.F([1,2,3],u.R)
B.pn=new A.F([9219,9313,9221,9222,9223,33807,33886,33806,33885,33809,33888,42003,42004,25618,9792,17453,50765,25636,25637,25638,25639,25640,26153,50766,50767,50768,50769,50770,50771],u.R)
B.po=new A.F([1960,1961],u.R)
B.pp=new A.F([2,3,4,5,6,7,8,14,27,54,60,61,68,85,86,87,88,89,90,91],u.R)
B.af=new A.F([911,912,913,914],u.R)
B.pq=new A.F([1131,1763],u.R)
B.pr=new A.F([1764,1765],u.R)
B.ps=new A.F([191,383,447,511,575,959,1855],u.R)
B.cP=new A.aL(B.r,0,A.K("aL<e>"))
B.pt=new A.F([320,321,322,323,324,325,326,384,385,386,387,388,391,392,395,396,447,448,449,450,452,459,461,462,470,471,511,512,513,516,517,518,575],u.R)
B.oN={MACROS:0,VBA:1,_VBA_PROJECT_CUR:2}
B.pu=new A.aL(B.oN,3,u.M)
B.pv=new A.F([1760,1761],u.R)
B.pw=new A.F([0,2],u.R)
B.px=new A.F([2101,2102,2103,2106,2107,2108,10835,10814,19011,19023,19024,19025,19038,10818,26736,10764,10824,18501,18507,34880],u.R)
B.py=new A.F([38401,54790,54792,54793,54796,54802,54806,63e3,13849,54810,54811,54812,54813,54816,30241,22050,30243,22052,22053,30249,54827,54828,54831,54834,54837,63030,54841,54850,54880,54882,22027,22116,13413,29801,54896,54897,54898,37895,38402,62996,13845,13837,37902,37903,37904,37905,37918,37919,54887,13928,29817],u.R)
B.pz=new A.F([0,30,258,259,260,262,295,301,302,496,513,521,523,524,525,526,527,529,531,532,762,763,764,804,805,1048,1051,1336,1564,2071,2074,2096,2610],u.R)
B.pA=new A.F([263,1574],u.R)
B.aU=new A.F([193,194,217,257,268,274],u.R)
B.pB=new A.F([18992,51761,27139,2054,2058,2133,2134],u.R)
B.pC=new A.F([256,768],u.R)
B.oR={inTable:0,tableDepth:1,rowEnd:2,innerCellEnd:3,innerRowEnd:4,tableDefinition:5,rowHeader:6,cellShading:7,_oldParagraph:8,paragraphSaveId:9,numberingInserted:10,numberingRevisionRecord:11,_unsupportedParagraph:12}
B.pD=new A.aL(B.oR,13,u.M)
B.pE=new A.F([1130,1131,1762,1763],u.R)
B.pF=new A.F([50790,51845,54890],u.R)
B.pG=new A.F([980,981],u.R)
B.pH=new A.F([19,20,21],u.R)
B.pI=A.dW("uR")
B.pJ=A.dW("nf")
B.pK=A.dW("qf")
B.pL=A.dW("G")
B.pM=A.dW("mn")
B.pN=A.dW("mo")
B.pO=A.dW("b0")
B.ag=new A.cV(0,"none")
B.pP=new A.cV(1,"partial")
B.pQ=new A.cV(2,"full")
B.R=new A.cV(3,"finish")
B.on=t([],u.s)
B.pR=new A.dJ(B.on,"")
B.pS=new A.eJ(null,null,!0,!1)
B.cQ=new A.cX("FFFFFF",!1)
B.pT=new A.cX("000000",!0)
B.pU=new A.cX("000000",!1)
B.pV=new A.cZ("000000",1,!0)
B.pW=new A.cZ("FFFFFF",1,!1)
B.cR=new A.cZ("000000",1,!1)
B.pX=new A.dK(null,B.aa)
B.ah=new A.bz(B.q,B.q)
B.pY=new A.dQ(59)
B.pZ=new A.dQ(70)})();(function staticFields(){$.jG=null
$.aV=A.h([],A.K("n<G>"))
$.nK=null
$.nc=null
$.nb=null
$.p9=null
$.p2=null
$.pc=null
$.lQ=null
$.lW=null
$.mS=null
$.k1=A.h([],A.K("n<r<G>?>"))
$.nZ=null
$.o_=null
$.o0=null
$.o1=null
$.mp=A.jl("_lastQuoRemDigits")
$.mq=A.jl("_lastQuoRemUsed")
$.eG=A.jl("_lastRemUsed")
$.mr=A.jl("_lastRem_nsh")
$.bi=A.qU()
$.p0=null})();(function lazyInitializers(){var t=hunkHelpers.lazyFinal,s=hunkHelpers.lazy
t($,"uT","ph",()=>A.lR("_$dart_dartClosure"))
t($,"uS","mZ",()=>A.lR("_$dart_dartClosure_dartJSInterop"))
t($,"ve","px",()=>A.nI(0))
t($,"vu","pE",()=>A.h([new J.fo()],A.K("n<ew>")))
t($,"uY","pk",()=>A.bP(A.iX({
toString:function(){return"$receiver$"}})))
t($,"uZ","pl",()=>A.bP(A.iX({$method$:null,
toString:function(){return"$receiver$"}})))
t($,"v_","pm",()=>A.bP(A.iX(null)))
t($,"v0","pn",()=>A.bP(function(){var $argumentsExpr$="$arguments$"
try{null.$method$($argumentsExpr$)}catch(r){return r.message}}()))
t($,"v3","pq",()=>A.bP(A.iX(void 0)))
t($,"v4","pr",()=>A.bP(function(){var $argumentsExpr$="$arguments$"
try{(void 0).$method$($argumentsExpr$)}catch(r){return r.message}}()))
t($,"v2","pp",()=>A.bP(A.nT(null)))
t($,"v1","po",()=>A.bP(function(){try{null.$method$}catch(r){return r.message}}()))
t($,"v6","pt",()=>A.bP(A.nT(void 0)))
t($,"v5","ps",()=>A.bP(function(){try{(void 0).$method$}catch(r){return r.message}}()))
t($,"vd","aQ",()=>A.eF(0))
t($,"vb","dh",()=>A.eF(1))
t($,"vc","pw",()=>A.eF(2))
t($,"v9","n0",()=>$.dh().aN(0))
t($,"v7","n_",()=>A.eF(1e4))
s($,"va","pv",()=>A.ch("^\\s*([+-]?)((0x[a-f0-9]+)|(\\d+)|([a-z0-9]+))\\s*$",!1))
t($,"v8","pu",()=>A.nI(8))
t($,"vt","as",()=>A.lZ(B.pL))
t($,"vm","n3",()=>A.er(B.nK))
t($,"vl","m7",()=>A.er(B.aN))
t($,"vk","pA",()=>A.er(B.nO))
t($,"vj","n2",()=>A.er(B.cD))
t($,"vg","n1",()=>A.er(B.nV))
t($,"vn","n4",()=>A.er(B.nW))
t($,"vi","pz",()=>A.iR(B.nN))
t($,"vh","py",()=>A.iR(B.nU))
t($,"vs","m8",()=>A.iR(B.nZ))
t($,"vq","n5",()=>A.iR(B.o_))
t($,"vr","pD",()=>A.mx($.m8(),$.n3(),257,286,15))
t($,"vp","pC",()=>A.mx($.n5(),$.m7(),0,30,15))
t($,"vo","pB",()=>A.mx(null,$.pA(),0,19,7))
t($,"uV","pj",()=>A.me(B.oC,!1))
t($,"uU","pi",()=>A.me(B.ou,!1))
t($,"vf","dX",()=>A.ch("^[a-fA-F0-9]{6}$",!0))})();(function nativeSupport(){!function(){var t=function(a){var n={}
n[a]=1
return Object.keys(hunkHelpers.convertToFastObject(n))[0]}
v.getIsolateTag=function(a){return t("___dart_"+a+v.isolateTag)}
var s="___dart_isolate_tags_"
var r=Object[s]||(Object[s]=Object.create(null))
var q="_ZxYxX"
for(var p=0;;p++){var o=t(q+"_"+p+"_")
if(!(o in r)){r[o]=1
v.isolateTag=o
break}}v.dispatchPropertyName=v.getIsolateTag("dispatch_record")}()
hunkHelpers.setOrUpdateInterceptorsByTag({ArrayBuffer:A.cO,SharedArrayBuffer:A.cO,ArrayBufferView:A.ep,DataView:A.eo,Int8Array:A.fI,Uint16Array:A.eq,Uint32Array:A.fJ,Uint8Array:A.bL})
hunkHelpers.setOrUpdateLeafTags({ArrayBuffer:true,SharedArrayBuffer:true,ArrayBufferView:false,DataView:true,Int8Array:true,Uint16Array:true,Uint32Array:true,Uint8Array:false})
A.bb.$nativeSuperclassTag="ArrayBufferView"
A.eP.$nativeSuperclassTag="ArrayBufferView"
A.eQ.$nativeSuperclassTag="ArrayBufferView"
A.bu.$nativeSuperclassTag="ArrayBufferView"})()
Function.prototype.$1=function(a){return this(a)}
Function.prototype.$2=function(a,b){return this(a,b)}
Function.prototype.$0=function(){return this()}
Function.prototype.$3=function(a,b,c){return this(a,b,c)}
Function.prototype.$4=function(a,b,c,d){return this(a,b,c,d)}
Function.prototype.$1$3=function(a,b,c){return this(a,b,c)}
Function.prototype.$1$1=function(a){return this(a)}
Function.prototype.$5=function(a,b,c,d,e){return this(a,b,c,d,e)}
convertAllToFastObject(w)
convertToFastObject($);(function(a){if(typeof document==="undefined"){a(null)
return}if(typeof document.currentScript!="undefined"){a(document.currentScript)
return}var t=document.scripts
function onLoad(b){for(var r=0;r<t.length;++r){t[r].removeEventListener("load",onLoad,false)}a(b.target)}for(var s=0;s<t.length;++s){t[s].addEventListener("load",onLoad,false)}})(function(a){v.currentScript=a
var t=A.uE
if(typeof dartMainRunner==="function"){dartMainRunner(t,[])}else{t([])}})})()