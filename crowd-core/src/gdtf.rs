//! Exporta el fixture virtual (8 canales por zona) como GDTF para importarlo en la consola.

use crate::model::Show;
use std::io::Write;
use std::path::Path;

const EFECTOS: [&str; 8] = ["Sólido", "Ola", "Pulso", "Radial", "Chispas", "Barrido", "Degradado", "Arcoíris"];

fn channel(offset: u32, attr: &str, name: &str, sets: &str) -> String {
    format!(
        r#"        <DMXChannel DMXBreak="1" Offset="{offset}" Highlight="None" Geometry="Body">
          <LogicalChannel Attribute="{attr}" Snap="No" Master="None" MibFade="0" DMXChangeTimeLimit="0">
            <ChannelFunction Name="{name}" Attribute="{attr}" OriginalAttribute="" DMXFrom="0/1" Default="0/1" PhysicalFrom="0" PhysicalTo="1" RealFade="0" RealAcceleration="0">{sets}</ChannelFunction>
          </LogicalChannel>
        </DMXChannel>
"#
    )
}

pub fn description(show: &Show) -> String {
    let id = uuid::Uuid::new_v4().to_string().to_uppercase();
    let mut fx_sets = String::from("\n");
    for (i, n) in EFECTOS.iter().enumerate() {
        let from = i * 32;
        fx_sets.push_str(&format!("              <ChannelSet Name=\"{n}\" DMXFrom=\"{from}/1\" PhysicalFrom=\"0\" PhysicalTo=\"1\"/>\n"));
    }
    fx_sets.push_str("            ");
    let chans = [
        channel(1, "Dimmer", "Dimmer", ""),
        channel(2, "ColorAdd_R", "Rojo", ""),
        channel(3, "ColorAdd_G", "Verde", ""),
        channel(4, "ColorAdd_B", "Azul", ""),
        channel(5, "Effects1", "Efecto", &fx_sets),
        channel(6, "Effects1Rate", "Velocidad", ""),
        channel(7, "Effects1Adjust1", "Tamaño", ""),
        channel(8, "Shutter1Strobe", "Estrobo", ""),
    ]
    .concat();
    let zonas: Vec<String> = show.zones.iter().enumerate().map(|(i, z)| format!("{} = dirección {}", z.name, i * 8 + 1)).collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="no" ?>
<GDTF DataVersion="1.1">
  <FixtureType Name="Zona de publico" ShortName="PX Zona" LongName="Pixel Crowd - zona de publico" Manufacturer="Pixel Crowd" Description="Una zona del publico con telefonos como pixeles. Parchea uno por zona, seguidos: {zonas}" FixtureTypeID="{id}" Thumbnail="" RefFT="">
    <AttributeDefinitions>
      <ActivationGroups/>
      <FeatureGroups>
        <FeatureGroup Name="Dimmer" Pretty="Dimmer"><Feature Name="Dimmer"/></FeatureGroup>
        <FeatureGroup Name="Color" Pretty="Color"><Feature Name="RGB"/></FeatureGroup>
        <FeatureGroup Name="Control" Pretty="Control"><Feature Name="Control"/></FeatureGroup>
        <FeatureGroup Name="Beam" Pretty="Beam"><Feature Name="Beam"/></FeatureGroup>
      </FeatureGroups>
      <Attributes>
        <Attribute Name="Dimmer" Pretty="Dim" Feature="Dimmer.Dimmer" PhysicalUnit="LuminousIntensity"/>
        <Attribute Name="ColorAdd_R" Pretty="R" Feature="Color.RGB" PhysicalUnit="ColorComponent"/>
        <Attribute Name="ColorAdd_G" Pretty="G" Feature="Color.RGB" PhysicalUnit="ColorComponent"/>
        <Attribute Name="ColorAdd_B" Pretty="B" Feature="Color.RGB" PhysicalUnit="ColorComponent"/>
        <Attribute Name="Effects1" Pretty="Efecto" Feature="Control.Control" PhysicalUnit="None"/>
        <Attribute Name="Effects1Rate" Pretty="Velocidad" Feature="Control.Control" PhysicalUnit="Frequency"/>
        <Attribute Name="Effects1Adjust1" Pretty="Tamano" Feature="Control.Control" PhysicalUnit="None"/>
        <Attribute Name="Shutter1Strobe" Pretty="Estrobo" Feature="Beam.Beam" PhysicalUnit="Frequency"/>
      </Attributes>
    </AttributeDefinitions>
    <Wheels/>
    <PhysicalDescriptions/>
    <Models>
      <Model Name="Body" Length="0.1" Width="0.1" Height="0.1" PrimitiveType="Cube"/>
    </Models>
    <Geometries>
      <Geometry Name="Body" Model="Body" Position="{{1,0,0,0}}{{0,1,0,0}}{{0,0,1,0}}{{0,0,0,1}}"/>
    </Geometries>
    <DMXModes>
      <DMXMode Name="8 canales" Geometry="Body">
        <DMXChannels>
{chans}        </DMXChannels>
        <Relations/>
        <FTMacros/>
      </DMXMode>
    </DMXModes>
    <Revisions>
      <Revision Text="Exportado por Pixel Crowd" Date="2026-01-01T00:00:00" UserID="0"/>
    </Revisions>
    <FTPresets/>
    <Protocols/>
  </FixtureType>
</GDTF>
"#,
        zonas = zonas.join(", ")
    )
}

pub fn write(show: &Show, path: &Path) -> Result<(), String> {
    let f = std::fs::File::create(path).map_err(|e| format!("No se pudo crear el archivo: {e}"))?;
    let mut z = zip::ZipWriter::new(f);
    let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    z.start_file("description.xml", opt).map_err(|e| e.to_string())?;
    z.write_all(description(show).as_bytes()).map_err(|e| e.to_string())?;
    z.finish().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn genera_gdtf() {
        let s = crate::model::Show::default();
        let d = super::description(&s);
        assert!(d.contains("Offset=\"8\""));
        assert!(d.contains("VIP = dirección 1"));
        let p = std::env::temp_dir().join("pcc-prueba.gdtf");
        super::write(&s, &p).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 300);
    }
}
