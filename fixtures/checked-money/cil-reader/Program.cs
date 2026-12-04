using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using System.IO;
using System.Linq;
using System;
using var stream = File.OpenRead(args.Single());
using var pe = new PEReader(stream);
if (!pe.HasMetadata) throw new InvalidDataException("missing metadata");
var md = pe.GetMetadataReader();
var types = md.TypeDefinitions.Select(h=>md.GetTypeDefinition(h)).Where(t=>md.GetString(t.Namespace)=="AttoGenerated" && md.GetString(t.Name)=="Functions").ToArray();
if(types.Length!=1) throw new InvalidDataException("ambiguous type");
var methods = types[0].GetMethods().Select(h=>md.GetMethodDefinition(h)).Where(m=>md.GetString(m.Name)=="status").ToArray();
if(methods.Length!=1) throw new InvalidDataException("ambiguous status");
var method=methods[0];
if((method.Attributes & MethodAttributes.Static)==0 || method.RelativeVirtualAddress==0) throw new InvalidDataException("invalid method");
var signature=md.GetBlobBytes(method.Signature);
// DEFAULT, four params, i8 return, four i8 parameters.
if(!signature.SequenceEqual(new byte[]{0,4,10,10,10,10,10})) throw new InvalidDataException("unexpected signature "+Convert.ToHexString(signature));
var body=pe.GetMethodBody(method.RelativeVirtualAddress);
if(body.ExceptionRegions.Length!=0) throw new InvalidDataException("unsupported EH");
if(!body.LocalSignature.IsNil){
    var locals=md.GetBlobBytes(md.GetStandaloneSignature(body.LocalSignature).Signature);
    // Exact compiler-reserved 21 i64 slots; interpreter still rejects every
    // local access opcode, so their initial values cannot affect the proof.
    if(!locals.SequenceEqual(new byte[]{7,21}.Concat(Enumerable.Repeat((byte)10,21)))) throw new InvalidDataException("unexpected local signature "+Convert.ToHexString(locals));
}
Console.WriteLine(JsonSerializer.Serialize(new {il=Convert.ToHexString(body.GetILBytes()!),maxStack=body.MaxStack,signature=Convert.ToHexString(signature)}));
