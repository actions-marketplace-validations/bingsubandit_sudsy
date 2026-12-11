<template>
  <div>
    <div></div>
    <img />
    <img>
    <div />
    <div>text</div>
    <MyCard></MyCard>
    <svg><path d="M0"></path></svg>
    <a @click="go" :href="u" v-if="ok">x</a>
    <a v-if="ok" :href="u" @click="go">x</a>
    <input v-bind="props" :id="i" v-model="m">
    <MyCard @card-open="go" @card-close="go" @click="go" />
  </div>
</template>
