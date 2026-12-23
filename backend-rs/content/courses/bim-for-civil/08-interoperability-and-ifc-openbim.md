# Interoperability and IFC / openBIM

Different teams use different authoring tools, and a project outlives any
one of them. **openBIM** is the principle of exchanging models through
**open, vendor-neutral standards** so no one is locked in and the data
survives. The central standard is **IFC (Industry Foundation Classes)**,
an open schema from **buildingSMART**, standardized as **ISO 16739**.

An IFC file describes objects as typed entities (**IfcPile**, **IfcBeam**,
**IfcWall**) with properties, relationships and geometry - so a model
authored in one tool can be read faithfully in another. A simplified STEP
(.ifc) snippet:

```text
#41 = IFCPROJECT('0aB...',#5,'Ring Road Bridge',$,$,$,$,(#12),#9);
#88 = IFCPILE('2xY...',#5,'Bored pile P-14',$,'D800',
              #90,#95,'P-14',.BORED.,.FRICTION.,$);
#95 = IFCPROPERTYSET('3kL...',#5,'Pset_PileCommon',$,(#96,#97));
#96 = IFCPROPERTYSINGLEVALUE('Diameter',$,IFCLENGTHMEASURE(800.),$);
#97 = IFCPROPERTYSINGLEVALUE('LoadBearing',$,IFCBOOLEAN(.T.),$);
```

Two more openBIM standards complete the exchange:

- **BCF (BIM Collaboration Format)** - carries *issues* (a clash, a query)
  as small files with a viewpoint and comments, separate from the heavy
  model. It is how coordination comments travel between tools.
- **IDS (Information Delivery Specification)** - a machine-readable way to
  state and *check* what information must be present (for example "every
  pile must have a Diameter and a LoadBearing property"), so you can
  validate a delivered IFC automatically.

Exchange needs are pinned by an **MVD (Model View Definition)** - a subset
of IFC for a purpose (for example coordination view) - so tools agree on
what to export.

```mermaid
graph LR
    A["Authoring tool A"] --> IFC["IFC open model"]
    B["Authoring tool B"] --> IFC
    IFC --> IDS["Validate against IDS"]
    IFC --> COORD["Coordination tool"]
    COORD --> BCF["BCF issues back to authors"]
```

Remember: openBIM keeps the data vendor-neutral and durable. IFC carries
the model, IDS says what must be in it, and BCF carries the conversation
about it.
