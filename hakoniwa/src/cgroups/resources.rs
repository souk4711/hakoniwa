use super::{Cpu, Memory, Pids, error::*};

/// Control groups resources builder.
#[derive(Clone, Default, Debug)]
pub struct Resources {
    pub(crate) slice: Option<String>,
    pub(crate) scope_prefix: Option<String>,
    cpu: Option<Cpu>,
    memory: Option<Memory>,
    pids: Option<Pids>,
}

impl Resources {
    /// Sets the parent systemd slice unit under which the container scope will be created
    /// in the cgroups v2 unified hierarchy.
    pub fn slice(&mut self, slice: &str) -> &mut Self {
        self.slice = Some(slice.into());
        self
    }

    /// Sets the prefix used to construct the transient systemd scope unit name
    /// (`{prefix}-{id}.scope`) in the cgroups v2 unified hierarchy.
    pub fn scope_prefix(&mut self, prefix: &str) -> &mut Self {
        self.scope_prefix = Some(prefix.into());
        self
    }

    /// Sets the cgroup cpu.
    pub fn cpu(&mut self, cpu: Cpu) -> &mut Self {
        self.cpu = Some(cpu);
        self
    }

    /// Sets the cgroup memory.
    pub fn memory(&mut self, memory: Memory) -> &mut Self {
        self.memory = Some(memory);
        self
    }

    /// Sets the cgroup pids.
    pub fn pids(&mut self, pids: Pids) -> &mut Self {
        self.pids = Some(pids);
        self
    }

    /// Build.
    pub(crate) fn build(&self) -> Result<oci_spec::runtime::LinuxResources> {
        let mut builder = oci_spec::runtime::LinuxResourcesBuilder::default();
        if let Some(res) = &self.cpu {
            builder = builder.cpu(res.build()?);
        }
        if let Some(res) = &self.memory {
            builder = builder.memory(res.build()?);
        }
        if let Some(res) = &self.pids {
            builder = builder.pids(res.build()?);
        }
        Ok(builder.build()?)
    }
}
